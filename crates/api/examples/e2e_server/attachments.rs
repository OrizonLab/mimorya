//! Files joined to a message (ADR-262), as the end-to-end model plays them:
//! recognised by their question, they are answered apart, not with the
//! reference scenario (`message-attachments.spec.ts`). The answer says how
//! many photos reached the model with their content, and whether the
//! document's text did, so the test reads what the model was given.

use std::sync::Arc;

use async_trait::async_trait;
use mimorya_agent::llm::{LlmError, LlmMessage, LlmProvider, LlmRequest, LlmResponse};

use crate::played;

/// The question `message-attachments.spec.ts` asks, the files joined.
pub const ASKED: &str = "Que montrent les fichiers joints ?";
/// A line of the document it joins.
const NOTE: &str = "Pression de la chaudière : 0,4 bar";

/// The platform model: questions on joined files are played here, the
/// rest goes on.
pub struct WithAttachments {
    others: Arc<dyn LlmProvider>,
}

impl WithAttachments {
    pub fn new(others: Arc<dyn LlmProvider>) -> Self {
        Self { others }
    }
}

#[async_trait]
impl LlmProvider for WithAttachments {
    fn id(&self) -> &str {
        self.others.id()
    }

    fn model(&self) -> &str {
        self.others.model()
    }

    async fn complete(&self, request: &LlmRequest) -> Result<LlmResponse, LlmError> {
        let Some(LlmMessage::User { content, images }) =
            request.messages.first().filter(|m| played::says(m, ASKED))
        else {
            return self.others.complete(request).await;
        };
        let photos = images.iter().filter(|image| image.data.is_some()).count();
        let note = if content.contains(NOTE) {
            "le relevé joint indique 0,4 bar"
        } else {
            "aucun relevé lu"
        };
        let answer = format!("Photos lues : {photos} ; {note}.");
        Ok(played::reply(self, &answer, Vec::new()))
    }
}
