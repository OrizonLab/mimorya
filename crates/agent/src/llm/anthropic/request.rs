//! Request body for the Messages API, from the provider-neutral request.

use serde_json::{Map, Value, json};

use super::advisor::{
    ADVISOR_BETA, THINKING_BINDING_BETA, advisor_tool, dropping_unbound_thinking,
    history_has_advisor,
};
use crate::llm::types::{IMAGE_GONE, LlmImage, LlmMessage, LlmRequest};

pub const DEFAULT_ANTHROPIC_MODEL: &str = "claude-opus-5-5";
pub const API_VERSION: &str = "2023-06-01";
pub const SERVER_FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

/// Models accepting `fallbacks: "default"` on the Claude API.
const SERVER_FALLBACK_MODELS: [&str; 4] = [
    "claude-fable-5-1",
    "claude-opus-5-5",
    "claude-opus-5",
    "claude-sonnet-5-5",
];

pub fn supports_server_fallback(model: &str) -> bool {
    SERVER_FALLBACK_MODELS.contains(&model)
}

/// Settings that shape every request of a provider instance.
#[derive(Debug, Clone)]
pub struct RequestSettings {
    pub model: String,
    pub max_output_tokens: u32,
    /// Opt into server-side fallback so that a policy decline is retried on
    /// the server-defined fallback model.
    pub server_side_fallback: bool,
    /// Stream tool inputs as generated; inputs are validated by the runtime anyway.
    pub eager_input_streaming: bool,
}

/// Assistant turns with native Anthropic content are replayed verbatim
/// (reasoning blocks included); others are rebuilt from text and tool calls.
pub fn to_anthropic_messages(messages: &[LlmMessage]) -> Vec<Value> {
    messages
        .iter()
        .map(|message| match message {
            LlmMessage::User { content, images } if images.is_empty() => {
                json!({ "role": "user", "content": content })
            }
            // The images first, as the provider advises, then the words.
            LlmMessage::User { content, images } => {
                let mut blocks: Vec<Value> = images.iter().map(image_block).collect();
                blocks.push(json!({ "type": "text", "text": content }));
                json!({ "role": "user", "content": blocks })
            }
            LlmMessage::ToolResults { results } => {
                let blocks: Vec<Value> = results
                    .iter()
                    .map(|r| {
                        let mut block = json!({
                            "type": "tool_result",
                            "tool_use_id": r.tool_call_id,
                            "content": r.content,
                        });
                        if r.is_error {
                            block["is_error"] = json!(true);
                        }
                        block
                    })
                    .collect();
                json!({ "role": "user", "content": blocks })
            }
            LlmMessage::Assistant { native: Some(native), .. } if native.provider == "anthropic" => {
                json!({ "role": "assistant", "content": native.content })
            }
            LlmMessage::Assistant { content, tool_calls, .. } => {
                let mut blocks = Vec::new();
                if !content.is_empty() {
                    blocks.push(json!({ "type": "text", "text": content }));
                }
                for call in tool_calls {
                    let input = if call.input.is_null() { json!({}) } else { call.input.clone() };
                    blocks.push(json!({ "type": "tool_use", "id": call.id, "name": call.name, "input": input }));
                }
                if blocks.is_empty() {
                    json!({ "role": "assistant", "content": content })
                } else {
                    json!({ "role": "assistant", "content": blocks })
                }
            }
        })
        .collect()
}

/// An image joined to a person's message (ADR-262), or the words saying it
/// is no longer there.
fn image_block(image: &LlmImage) -> Value {
    match &image.data {
        Some(data) => json!({
            "type": "image",
            "source": { "type": "base64", "media_type": image.media_type, "data": data.as_ref() },
        }),
        None => json!({ "type": "text", "text": IMAGE_GONE }),
    }
}

pub fn build_body(settings: &RequestSettings, request: &LlmRequest) -> Value {
    let mut body = Map::new();
    body.insert("model".into(), json!(settings.model));
    body.insert(
        "max_tokens".into(),
        json!(
            request
                .max_output_tokens
                .unwrap_or(settings.max_output_tokens)
        ),
    );
    body.insert("system".into(), json!(request.system));
    body.insert(
        "messages".into(),
        Value::Array(to_anthropic_messages(&request.messages)),
    );
    // Caches the stable prefix (tools + system).
    body.insert("cache_control".into(), json!({ "type": "ephemeral" }));
    body.insert("stream".into(), json!(true));
    let mut tools: Vec<Value> = request
        .tools
        .iter()
        .map(|t| {
            let mut tool = json!({
                "name": t.name,
                "description": t.description,
                "input_schema": t.input_schema,
            });
            if settings.eager_input_streaming {
                tool["eager_input_streaming"] = json!(true);
            }
            tool
        })
        .collect();
    // The advisor, last: the platform's tools keep their place.
    tools.extend(request.advisor.as_ref().map(advisor_tool));
    if !tools.is_empty() {
        body.insert("tools".into(), Value::Array(tools));
        body.insert("tool_choice".into(), json!({ "type": "auto" }));
    }
    if let Some(thinking) = unbound_thinking(settings, request) {
        body.insert("thinking".into(), thinking);
    }
    if let Some(effort) = request.effort {
        body.insert("output_config".into(), json!({ "effort": effort }));
    }
    if settings.server_side_fallback {
        body.insert("fallbacks".into(), json!("default"));
    }
    Value::Object(body)
}

/// The reasoning bound to tools since changed, dropped rather than refused.
fn unbound_thinking(settings: &RequestSettings, request: &LlmRequest) -> Option<Value> {
    request
        .drop_unbound_thinking
        .then(|| dropping_unbound_thinking(&settings.model))
        .flatten()
}

/// The betas a request is sent under: the server-side fallback, the advisor
/// while it is given or its blocks are in the history, and the control of
/// reasoning bound to changed tools.
pub fn betas(settings: &RequestSettings, request: &LlmRequest) -> Vec<&'static str> {
    let mut betas = Vec::new();
    if settings.server_side_fallback {
        betas.push(SERVER_FALLBACK_BETA);
    }
    if request.advisor.is_some() || history_has_advisor(&request.messages) {
        betas.push(ADVISOR_BETA);
    }
    if unbound_thinking(settings, request).is_some() {
        betas.push(THINKING_BINDING_BETA);
    }
    betas
}
