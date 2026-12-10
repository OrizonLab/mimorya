//! Conversations of the signed-in user, their messages and the runs they
//! started; starting, renaming or archiving one, and sending a message.

use mimorya_core::conversation_summary::not_replayed;
use mimorya_core::tools::Citation as ToolCitation;
use mimorya_db::repositories::conversation_summaries::SummaryRow;
use mimorya_db::repositories::conversations::{ConversationRow, MessageRow};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use super::attachments::MessageAttachment;
use super::runs::{RunRef, RunStatus, Verification};
use super::stored::{stored, stored_text};
use super::time_saved::RequestFeedback;
use crate::http::{iso, trimmed, trimmed_opt};

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummary {
    pub id: Uuid,
    pub title: String,
    pub updated_at: String,
    /// The service it is held in, `slack` (a thread, ADR-127) or
    /// `telegram` (its author's private chat with the bot, until a new
    /// conversation is opened there, ADR-135): its author's messages there
    /// follow it, and are answered there.
    pub gateway: Option<String>,
    /// Archived by its owner: listed apart, until restored.
    pub archived: bool,
}

impl ConversationSummary {
    /// `c`, held on `gateway`, if any.
    pub fn held(c: &ConversationRow, gateway: Option<String>) -> Self {
        Self {
            id: c.id,
            title: c.title.clone(),
            updated_at: iso(&c.updated_at),
            gateway,
            archived: c.archived_at.is_some(),
        }
    }
}

/// A conversation opened in the application: held in no thread.
impl From<&ConversationRow> for ConversationSummary {
    fn from(c: &ConversationRow) -> Self {
        Self::held(c, None)
    }
}

/// `GET /conversations`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConversationList {
    pub conversations: Vec<ConversationSummary>,
    /// When older ones were left out, how many are listed at most: the
    /// most recent ones (ADR-238).
    pub cut_at: Option<u32>,
}

/// `POST /conversations`.
#[derive(Debug, Serialize, TS)]
pub struct ConversationCreated {
    pub conversation: ConversationSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    User,
    Assistant,
}

/// A source the agent's answer relies on: an identifier returned by a tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
}

impl From<&ToolCitation> for Citation {
    fn from(c: &ToolCitation) -> Self {
        Self {
            kind: c.kind.clone(),
            id: c.id.clone(),
            label: c.label.clone(),
        }
    }
}

/// What the platform records with a message (`messages.metadata`): written
/// with this type (`services::runs`), read back with it, a key off the
/// contract being an error.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct MessageMetadata {
    /// How the run that wrote the message ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub status: Option<RunStatus>,
    /// The first sources collected by the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub evidence: Option<Vec<Citation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verification: Option<Verification>,
    /// What the message is to its mission, in a mission's conversation
    /// (ADR-089).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mission: Option<MissionPart>,
    /// The inbound hook whose delivery sent the message, as its author's
    /// (ADR-109): its instruction, then what was posted, enclosed.
    #[serde(
        default,
        rename = "inboundHookId",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub inbound_hook_id: Option<Uuid>,
    /// The service its author wrote it from: their company's Slack
    /// application (`slack`, ADR-127) or Telegram bot (`telegram`, ADR-135).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gateway: Option<String>,
}

/// What a message is to its mission (ADR-089).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MissionPart {
    /// The mission, as its owner entrusted it: its first stage's request.
    Brief,
    /// What a later stage starts from, sent by the platform.
    Resumption,
    /// The note a stage that spent its budget ended with.
    Progress,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: Uuid,
    pub role: MessageRole,
    pub content: String,
    pub run_id: Option<Uuid>,
    pub metadata: MessageMetadata,
    pub created_at: String,
    /// The files its author joined to it, in their order (ADR-262).
    pub attachments: Vec<MessageAttachment>,
}

impl Message {
    pub fn from_row(m: &MessageRow, attachments: Vec<MessageAttachment>) -> anyhow::Result<Self> {
        Ok(Self {
            id: m.id,
            role: stored_text("message role", &m.role)?,
            content: m.content.clone(),
            run_id: m.run_id,
            metadata: stored("message metadata", &m.metadata)?,
            created_at: iso(&m.created_at),
            attachments,
        })
    }
}

/// What the assistant keeps of a conversation's earlier messages (ADR-145,
/// ADR-146): their summary, which it rereads instead of them, the last
/// message it covers and how many its text reflects; how many of the
/// messages up to it its text does not reflect, erased by the retention
/// with older ones (ADR-256); and how many of the messages after it, should
/// it lag, are neither summarised nor reread yet (ADR-149).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HistorySummary {
    /// None once erased by the retention (ADR-256).
    pub summary: Option<String>,
    pub through_message_id: Uuid,
    /// The messages its text reflects, up to the last it covers: none
    /// without a text.
    pub folded_messages: i32,
    /// The messages up to the last it covers, before those, that it no
    /// longer reflects: all of them once its text is erased.
    pub not_reflected: i32,
    pub not_replayed: i32,
}

impl HistorySummary {
    /// `s`, which `covered` messages reach up to and `after` follow.
    pub fn of(s: &SummaryRow, covered: i64, after: i64) -> Self {
        let after = usize::try_from(after).unwrap_or(0);
        let not_reflected = covered.saturating_sub(i64::from(s.folded_messages)).max(0);
        Self {
            summary: s.content.clone(),
            through_message_id: s.through_message_id,
            folded_messages: s.folded_messages,
            not_reflected: i32::try_from(not_reflected).unwrap_or(i32::MAX),
            not_replayed: i32::try_from(not_replayed(after)).unwrap_or(i32::MAX),
        }
    }
}

/// `GET /conversations/{id}`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConversationDetail {
    pub conversation: ConversationSummary,
    /// Its most recent messages, oldest first.
    pub messages: Vec<Message>,
    /// How many earlier messages are not among them (ADR-238).
    pub messages_left_out: i64,
    pub runs: Vec<RunRef>,
    /// The summary of its earlier messages, once there is one (ADR-145).
    pub history_summary: Option<HistorySummary>,
    /// The instant before which the retention deleted its messages, once it
    /// deleted some (ADR-256).
    pub messages_purged_before: Option<String>,
    /// Its requests listed that came to their end, which the person may
    /// say saved them time, with their answer (ADR-245).
    pub feedback: Vec<RequestFeedback>,
}

/// `POST /conversations/{id}/messages`: the run started for the message.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MessageAccepted {
    pub run_id: Uuid,
    pub message_id: Uuid,
}

/// Body of `POST /conversations`.
#[derive(Deserialize, Validate, TS)]
#[serde(deny_unknown_fields)]
pub struct NewConversation {
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(min = 1, max = 120))]
    #[ts(optional)]
    pub title: Option<String>,
}

/// Body of `PATCH /conversations/{id}`.
#[derive(Deserialize, Validate, TS)]
#[serde(deny_unknown_fields)]
pub struct ConversationChanges {
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(min = 1, max = 120))]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub archived: Option<bool>,
}

/// Body of `POST /conversations/{id}/messages`: words, files joined
/// beforehand (ADR-262), or both.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewMessage {
    /// Empty only with files.
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(max = 8000))]
    pub content: String,
    /// The files joined and not sent yet, in the order the message gives
    /// them.
    #[serde(default)]
    #[ts(optional)]
    #[validate(length(max = 5))]
    pub attachment_ids: Option<Vec<Uuid>>,
}
