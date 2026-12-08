//! What Slack sends when a person presses one of the application's buttons
//! (`block_actions`), signed as its events, read once for any of them: a
//! validation's (`interactions`, ADR-129) or an answer to whether a request
//! saved the person time (`time_saved`, ADR-251). Only what names a
//! workspace, a person, a conversation and its message as Slack writes
//! them, with one button pressed, is read.

use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

use super::events::{is_person, is_workspace};

/// The most blocks a message holds (Slack refuses more than 50).
const MAX_BLOCKS: usize = 50;

/// Any conversation the application writes in.
static CHANNEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[CDG][A-Z0-9]{2,30}$").expect("valid regex"));
/// A message's timestamp, which names it in its conversation.
static TIMESTAMP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{1,12}\.[0-9]{1,9}$").expect("valid regex"));

/// A button pressed, as Slack sent it: by whom, where, which.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Press {
    /// The workspace it was pressed in.
    pub team_id: String,
    /// Who pressed it (`U…`).
    pub person: String,
    /// The conversation of the message.
    pub channel: String,
    /// The message the button is in.
    pub message_ts: String,
    /// The thread it is in, if any.
    pub thread_ts: Option<String>,
    /// The button: its name, what it carries, and its block.
    pub action_id: String,
    pub value: String,
    pub block_id: Option<String>,
    /// The message's blocks, as Slack holds them.
    pub blocks: Vec<Value>,
}

/// The press `payload` (the JSON Slack posts, form-encoded, as `payload`)
/// tells, if it is one button pressed in a message.
pub(super) fn press(payload: &str) -> Option<Press> {
    let payload: Value = serde_json::from_str(payload).ok()?;
    if payload.get("type")?.as_str()? != "block_actions" {
        return None;
    }
    let text = |value: &Value, key: &str| value.get(key)?.as_str().map(str::to_owned);
    let team_id = text(payload.get("team")?, "id")?;
    let person = text(payload.get("user")?, "id")?;
    let container = payload.get("container")?;
    let channel = text(container, "channel_id")?;
    let message_ts = text(container, "message_ts")?;
    let thread_ts = text(container, "thread_ts");
    // One button pressed at a time.
    let [action] = payload.get("actions")?.as_array()?.as_slice() else {
        return None;
    };
    let action_id = text(action, "action_id")?;
    let value = text(action, "value")?;
    let block_id = text(action, "block_id");
    let blocks = payload
        .get("message")
        .and_then(|m| m.get("blocks"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let named = is_workspace(&team_id)
        && is_person(&person)
        && CHANNEL.is_match(&channel)
        && TIMESTAMP.is_match(&message_ts)
        && thread_ts.as_deref().is_none_or(|ts| TIMESTAMP.is_match(ts))
        && blocks.len() <= MAX_BLOCKS;
    named.then_some(Press {
        team_id,
        person,
        channel,
        message_ts,
        thread_ts,
        action_id,
        value,
        block_id,
        blocks,
    })
}
