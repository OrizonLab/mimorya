//! Conversations of the signed-in user and the messages that start agent
//! runs, with the files joined to them (ADR-262).

use std::collections::{HashMap, HashSet};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use mimorya_core::DomainError;
use mimorya_db::repositories::conversation_summaries::{
    conversation_summary, count_messages_after,
};
use mimorya_db::repositories::conversations::{
    ConversationPatch, ConversationRow, create_conversation, get_conversation, list_conversations,
    list_messages, update_conversation,
};
use mimorya_db::repositories::gateway_threads::conversations_held;
use mimorya_db::repositories::message_attachments::attachments_of_messages;
use mimorya_db::repositories::request_outcomes::answerable;
use mimorya_db::repositories::runs::list_runs_for_conversation;
use serde::Deserialize;
use validator::Validate;

use crate::app::AppState;
use crate::contract::{
    ConversationChanges, ConversationCreated, ConversationDetail, ConversationList,
    ConversationSummary, Done, HistorySummary, Message, MessageAccepted, MessageAttachment,
    NewConversation, NewMessage, RequestFeedback,
};
use crate::http::{ApiResult, Body, PathId, Query, iso};
use crate::plugins::Auth;
use crate::services::AuthIdentity;
use crate::services::listing::{most_recent, read_limit};
use crate::services::runs::EMPTY_MESSAGE;

/// The conversations listed, the latest updated first (ADR-238).
const CONVERSATION_PAGE: u32 = 100;
const MESSAGE_PAGE: i64 = 200;
const RUN_PAGE: i64 = 20;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/conversations", get(list).post(create))
        .route("/conversations/{id}", get(detail).patch(update))
        .route("/conversations/{id}/messages", post(post_message))
}

#[derive(Deserialize, Validate)]
#[serde(deny_unknown_fields)]
struct ListQuery {
    /// The archived ones instead of the others.
    #[serde(default)]
    archived: bool,
}

async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<ConversationList>> {
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let (user, limit) = (identity.user_id, read_limit(CONVERSATION_PAGE));
    let rows = list_conversations(&mut tx, user, query.archived, limit).await?;
    let (rows, cut_at) = most_recent(rows, CONVERSATION_PAGE);
    let ids: Vec<_> = rows.iter().map(|c| c.id).collect();
    let mut held = conversations_held(&mut tx, &ids).await?;
    tx.commit().await?;
    Ok(Json(ConversationList {
        conversations: rows
            .iter()
            .map(|c| ConversationSummary::held(c, held.remove(&c.id)))
            .collect(),
        cut_at,
    }))
}

async fn create(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NewConversation>,
) -> ApiResult<(StatusCode, Json<ConversationCreated>)> {
    state.access.context(identity).await?.require("agent:use")?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let row = create_conversation(
        &mut tx,
        identity.tenant_id,
        identity.user_id,
        body.title.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ConversationCreated {
            conversation: (&row).into(),
        }),
    ))
}

/// The conversation if it belongs to the caller; "not found" otherwise.
async fn owned(
    tx: &mut mimorya_db::TenantTx,
    identity: AuthIdentity,
    id: uuid::Uuid,
) -> ApiResult<ConversationRow> {
    get_conversation(tx, id)
        .await?
        .filter(|c| c.owner_user_id == identity.user_id)
        .ok_or_else(|| DomainError::not_found("Conversation introuvable").into())
}

async fn detail(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<ConversationDetail>> {
    // One snapshot: the messages counted are those listed and the earlier
    // ones, whatever is written meanwhile.
    let mut tx = state.db.begin_snapshot(identity.tenant_id).await?;
    let conversation = owned(&mut tx, identity, id).await?;
    let all_messages = count_messages_after(&mut tx, id, None).await?;
    let messages = list_messages(&mut tx, id, MESSAGE_PAGE).await?;
    let runs = list_runs_for_conversation(&mut tx, id, RUN_PAGE).await?;
    let gateway = conversations_held(&mut tx, &[id]).await?.remove(&id);
    let run_ids: Vec<uuid::Uuid> = runs.iter().map(|run| run.id).collect();
    let feedback = answerable(&mut tx, identity.user_id, &run_ids).await?;
    let message_ids: Vec<uuid::Uuid> = messages.iter().map(|message| message.id).collect();
    let mut attachments: HashMap<uuid::Uuid, Vec<MessageAttachment>> = HashMap::new();
    for file in attachments_of_messages(&mut tx, &message_ids).await? {
        if let Some(message_id) = file.message_id {
            attachments
                .entry(message_id)
                .or_default()
                .push((&file).into());
        }
    }
    let summary = match conversation_summary(&mut tx, id).await? {
        Some(summary) => {
            let after = Some(summary.through_message_id);
            let count = count_messages_after(&mut tx, id, after).await?;
            let covered = all_messages.saturating_sub(count);
            Some(HistorySummary::of(&summary, covered, count))
        }
        None => None,
    };
    tx.commit().await?;
    Ok(Json(ConversationDetail {
        conversation: ConversationSummary::held(&conversation, gateway),
        messages: messages
            .iter()
            .map(|m| Message::from_row(m, attachments.remove(&m.id).unwrap_or_default()))
            .collect::<anyhow::Result<_>>()?,
        messages_left_out: all_messages
            .saturating_sub(i64::try_from(messages.len()).unwrap_or(i64::MAX)),
        runs: runs.iter().map(Into::into).collect(),
        history_summary: summary,
        messages_purged_before: conversation.messages_purged_before.as_ref().map(iso),
        feedback: feedback
            .into_iter()
            .map(|(run_id, minutes)| RequestFeedback { run_id, minutes })
            .collect(),
    }))
}

async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<ConversationChanges>,
) -> ApiResult<Json<Done>> {
    let mut tx = state.db.begin(identity.tenant_id).await?;
    owned(&mut tx, identity, id).await?;
    let patch = ConversationPatch {
        title: body.title,
        archived_at: body.archived.map(|archived| archived.then(Utc::now)),
    };
    update_conversation(&mut tx, id, patch).await?;
    tx.commit().await?;
    Ok(Json(Done::OK))
}

/// Words, files joined beforehand (ADR-262), or both.
async fn post_message(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<NewMessage>,
) -> ApiResult<(StatusCode, Json<MessageAccepted>)> {
    let attachments = body.attachment_ids.unwrap_or_default();
    if body.content.is_empty() && attachments.is_empty() {
        return Err(DomainError::validation(EMPTY_MESSAGE).into());
    }
    if attachments.iter().collect::<HashSet<_>>().len() != attachments.len() {
        return Err(
            DomainError::validation("Un fichier n’est joint qu’une fois à un message.").into(),
        );
    }
    let started = state
        .runs
        .send_with_files(identity, id, &body.content, &attachments)
        .await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(MessageAccepted {
            run_id: started.run_id,
            message_id: started.message_id,
        }),
    ))
}
