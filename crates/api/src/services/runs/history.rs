//! The history a conversation's new run is given (ADR-145): its summary, as
//! data, then the latest messages the summary does not cover, as plain text
//! turns (tool exchanges stay in their runs). Without a summary, the latest
//! messages alone; with its text erased by the retention (ADR-256), the
//! latest of those after it alone. The files a person joined to them go
//! with their words, those of the request first (ADR-262, `turn_files.rs`),
//! once the run screened their documents (`joined_turn.rs`).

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
    pub history: Earlier,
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

/// A conversation's history before a request, the files of its messages
/// still to screen before the model is given it.
#[derive(Debug)]
pub struct Earlier {
    summary: Option<LlmMessage>,
    turns: Vec<EarlierTurn>,
}

#[derive(Debug)]
enum EarlierTurn {
    Person {
        words: String,
        files: Vec<AttachedFile>,
    },
    Assistant(String),
}

impl Earlier {
    /// The files joined to its messages.
    pub fn files_mut(&mut self) -> impl Iterator<Item = &mut AttachedFile> {
        self.turns
            .iter_mut()
            .filter_map(|turn| match turn {
                EarlierTurn::Person { files, .. } => Some(files),
                EarlierTurn::Assistant(_) => None,
            })
            .flatten()
    }

    /// Its messages, as the model reads them.
    pub fn messages(self) -> Vec<LlmMessage> {
        let turns = self.turns.into_iter().map(|turn| match turn {
            EarlierTurn::Person { words, files } => {
                let (text, images) = with_attachments(&words, &files);
                LlmMessage::user_with_images(text, images)
            }
            EarlierTurn::Assistant(words) => LlmMessage::assistant(words),
        });
        self.summary.into_iter().chain(turns).collect()
    }
}

fn history_of(
    summary: Option<SummaryRow>,
    messages: Vec<MessageRow>,
    files: &mut HashMap<Uuid, Vec<AttachedFile>>,
) -> Earlier {
    let summary = summary
        .and_then(|s| s.content)
        .map(|text| summary_message(&text));
    let turns = messages
        .into_iter()
        .filter(|m| !m.content.trim().is_empty())
        .map(|m| match m.role.as_str() {
            "user" => EarlierTurn::Person {
                files: files.remove(&m.id).unwrap_or_default(),
                words: m.content,
            },
            _ => EarlierTurn::Assistant(m.content),
        })
        .collect();
    Earlier { summary, turns }
}
