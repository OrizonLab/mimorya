//! Conversion between the provider-neutral message format and Chat
//! Completions messages.

use serde_json::{Value, json};

use crate::llm::types::{IMAGE_GONE, LlmImage, LlmMessage, StopReason};

/// Invalid JSON is passed on as-is: schema validation rejects it and tells the model.
pub fn parse_arguments(raw: &str) -> Value {
    if raw.is_empty() {
        return json!({});
    }
    serde_json::from_str(raw).unwrap_or_else(|_| json!({ "__invalid_json__": raw }))
}

pub fn to_openai_messages(system: &str, messages: &[LlmMessage]) -> Vec<Value> {
    let mut result = vec![json!({ "role": "system", "content": system })];
    for message in messages {
        match message {
            LlmMessage::User { content, images } if images.is_empty() => {
                result.push(json!({ "role": "user", "content": content }))
            }
            // The words, then the images joined to them (ADR-262).
            LlmMessage::User { content, images } => {
                let mut parts = vec![json!({ "type": "text", "text": content })];
                parts.extend(images.iter().map(image_part));
                result.push(json!({ "role": "user", "content": parts }))
            }
            LlmMessage::Assistant {
                content,
                tool_calls,
                ..
            } => {
                let mut entry = json!({
                    "role": "assistant",
                    "content": if content.is_empty() { Value::Null } else { json!(content) },
                });
                if !tool_calls.is_empty() {
                    entry["tool_calls"] = tool_calls
                        .iter()
                        .map(|c| {
                            let input = if c.input.is_null() {
                                json!({})
                            } else {
                                c.input.clone()
                            };
                            json!({
                                "id": c.id,
                                "type": "function",
                                "function": { "name": c.name, "arguments": input.to_string() },
                            })
                        })
                        .collect();
                }
                result.push(entry);
            }
            LlmMessage::ToolResults { results } => {
                for r in results {
                    result.push(json!({ "role": "tool", "tool_call_id": r.tool_call_id, "content": r.content }));
                }
            }
        }
    }
    result
}

/// An image as a Chat Completions part: a data URL, or the words saying it
/// is no longer there.
fn image_part(image: &LlmImage) -> Value {
    match &image.data {
        Some(data) => json!({
            "type": "image_url",
            "image_url": { "url": format!("data:{};base64,{data}", image.media_type) },
        }),
        None => json!({ "type": "text", "text": IMAGE_GONE }),
    }
}

pub fn map_finish_reason(reason: Option<&str>, has_tool_calls: bool) -> StopReason {
    if has_tool_calls || reason == Some("tool_calls") {
        return StopReason::ToolUse;
    }
    match reason {
        Some("stop") => StopReason::EndTurn,
        Some("length") => StopReason::MaxTokens,
        Some("content_filter") => StopReason::Refusal,
        _ => StopReason::Other,
    }
}
