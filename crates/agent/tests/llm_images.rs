//! Images a person joins to a message (ADR-262), as each adapter sends
//! them, and as a run's checkpoint keeps them: named, never held.

use std::sync::Arc;

use mimorya_agent::llm::anthropic::{RequestSettings, build_body};
use mimorya_agent::llm::openai_compatible::to_openai_messages;
use mimorya_agent::llm::{IMAGE_GONE, LlmImage, LlmMessage, LlmRequest};
use serde_json::json;
use uuid::Uuid;

fn photo(loaded: bool) -> LlmImage {
    LlmImage {
        attachment_id: Uuid::nil(),
        media_type: "image/jpeg".into(),
        data: loaded.then(|| Arc::from("/9j/4AAQ")),
    }
}

#[test]
fn anthropic_receives_the_images_before_the_words_and_is_told_of_one_gone() {
    let messages = vec![LlmMessage::user_with_images(
        "Que voyez-vous ?",
        vec![photo(true), photo(false)],
    )];
    let settings = RequestSettings {
        model: "claude-opus-5-5".into(),
        max_output_tokens: 1_000,
        server_side_fallback: false,
        eager_input_streaming: false,
    };
    let body = build_body(&settings, &LlmRequest::new("Consignes", messages));
    assert_eq!(
        body["messages"][0],
        json!({ "role": "user", "content": [
            { "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": "/9j/4AAQ" } },
            { "type": "text", "text": IMAGE_GONE },
            { "type": "text", "text": "Que voyez-vous ?" },
        ] })
    );
    // Words alone stay a string, as before.
    let plain = build_body(
        &settings,
        &LlmRequest::new("Consignes", vec![LlmMessage::user("Bonjour")]),
    );
    assert_eq!(
        plain["messages"][0],
        json!({ "role": "user", "content": "Bonjour" })
    );
}

#[test]
fn a_compatible_provider_receives_the_words_then_the_images_as_data_urls() {
    let messages = vec![LlmMessage::user_with_images(
        "Que voyez-vous ?",
        vec![photo(true), photo(false)],
    )];
    let sent = to_openai_messages("Consignes", &messages);
    assert_eq!(
        sent[1],
        json!({ "role": "user", "content": [
            { "type": "text", "text": "Que voyez-vous ?" },
            { "type": "image_url", "image_url": { "url": "data:image/jpeg;base64,/9j/4AAQ" } },
            { "type": "text", "text": IMAGE_GONE },
        ] })
    );
}

#[test]
fn a_checkpoint_names_an_image_and_never_holds_its_bytes() {
    let message = LlmMessage::user_with_images("Voici", vec![photo(true)]);
    let kept = serde_json::to_value(&message).unwrap();
    assert_eq!(
        kept,
        json!({ "role": "user", "content": "Voici", "images": [
            { "attachmentId": Uuid::nil(), "mediaType": "image/jpeg" }
        ] })
    );
    let LlmMessage::User { images, .. } = serde_json::from_value(kept).unwrap() else {
        panic!("a user message");
    };
    assert_eq!(images, [photo(false)]);
    assert!(!format!("{:?}", photo(true)).contains("4AAQ"));
    // A message without images is kept as before.
    assert_eq!(
        serde_json::to_value(LlmMessage::user("Bonjour")).unwrap(),
        json!({ "role": "user", "content": "Bonjour" })
    );
}
