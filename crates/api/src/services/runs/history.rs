//! The history a conversation's new run is given (ADR-145): its summary, as
//! data, then the latest messages the summary does not cover, as plain text
//! turns (tool exchanges stay in their runs). Without a summary, the latest
//! messages alone; with its text erased by the retention (ADR-256), the
//! latest of those after it alone. The files a person joined to them go
//! with their words, those of the request first (ADR-262, `turn_files.rs`).

use std::collections::HashMap;
use std::iter::once;

use mimorya_agent::llm::LlmMessage;
use mimorya_agent::runtime::{AttachedFile, summary_message, with_attachments};
use mimorya_core::conversation_summary::REPLAYED_MESSAGES;
use mimorya_db::TenantTx;
use mimorya_db::repositories::conversation_summaries::{
    SummaryRow, conversation_summary, latest_messages_after,
};
use mimorya_db::repositories::conversations::MessageRow;
use mimorya_db::repositories::runs::RunRow;
use uuid::Uuid;

use super::turn_files::files_given;

/// Messages replayed word for word at most: what the summary does not
/// cover yet, should it lag.
const HISTORY_LIMIT: i64 = REPLAYED_MESSAGES as i64;

/// What a turn's run is first given.
pub struct OpeningTurn {
    /// Its conversation's history before its request.
    pub history: Vec<LlmMessage>,
    /// The request's words.
    pub text: String,
    /// The files joined to it.
    pub files: Vec<AttachedFile>,
}

/// What the run of the request `request_id`, the newest message of
/// `conversation_id`, is first given. `None` when the request is no longer
/// there.
pub async fn opening_turn(
    tx: &mut TenantTx,
    conversation_id: Uuid,
    request_id: Uuid,
) -> anyhow::Result<Option<OpeningTurn>> {
    // The turn added its request last: nothing else is added until its run
    // runs, and a summary never covers the newest message.
    let summary = conversation_summary(tx, conversation_id).await?;
    let through = summary.as_ref().map(|s| s.through_message_id);
    let mut messages =
        latest_messages_after(tx, conversation_id, through, HISTORY_LIMIT + 1).await?;
    let Some(at) = messages.iter().position(|m| m.id == request_id) else {
        return Ok(None);
    };
    let request = messages.remove(at);
    let newest_first: Vec<Uuid> = once(request.id)
        .chain(
            messages
                .iter()
                .rev()
                .filter(|m| m.role == "user")
                .map(|m| m.id),
        )
        .collect();
    let mut files = files_given(tx, &newest_first).await?;
    Ok(Some(OpeningTurn {
        files: files.remove(&request.id).unwrap_or_default(),
        history: history_of(summary, messages, &mut files),
        text: request.content,
    }))
}

/// What a queued turn's run is first given (ADR-085). `None` when its
/// request is no longer there.
pub async fn queued_turn(tx: &mut TenantTx, run: &RunRow) -> anyhow::Result<Option<OpeningTurn>> {
    let (Some(conversation_id), Some(request_id)) = (run.conversation_id, run.request_message_id)
    else {
        return Ok(None);
    };
    opening_turn(tx, conversation_id, request_id).await
}

fn history_of(
    summary: Option<SummaryRow>,
    messages: Vec<MessageRow>,
    files: &mut HashMap<Uuid, Vec<AttachedFile>>,
) -> Vec<LlmMessage> {
    let summary = summary
        .and_then(|s| s.content)
        .map(|text| summary_message(&text));
    let turns = messages
        .into_iter()
        .filter(|m| !m.content.trim().is_empty())
        .map(|m| {
            if m.role == "user" {
                let joined = files.remove(&m.id).unwrap_or_default();
                let (text, images) = with_attachments(&m.content, &joined);
                LlmMessage::user_with_images(text, images)
            } else {
                LlmMessage::assistant(m.content)
            }
        });
    summary.into_iter().chain(turns).collect()
}
