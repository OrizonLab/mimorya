//! A question on the platform itself (ADR-241), as the end-to-end model
//! plays it: recognised by its question, it is answered apart, not with the
//! reference scenario (`manual-answers.spec.ts`). The model reads the
//! section of the manual that answers it, then answers from what it read,
//! which the conversation cites; without it in the result, it says so.

use std::sync::Arc;

use async_trait::async_trait;
use mimorya_agent::llm::{LlmError, LlmMessage, LlmProvider, LlmRequest, LlmResponse, LlmToolCall};
use mimorya_agent::tools::platform::MANUAL_READ;
use serde_json::json;

use crate::played;

/// The question `manual-answers.spec.ts` asks.
pub const ASKED: &str = "Où est-ce que je choisis le niveau d’autonomie de l’assistant ?";
/// The answer it reads, given only when the section read says it.
pub const ANSWER: &str = "Dans l’administration, onglet « Circuit de validation » : la carte \
« Niveau d’autonomie de l’assistant ». Choisissez un niveau, puis « Enregistrer le niveau ».";
/// What the section read must say for the answer to be given.
const READ: &str = "Cliquez sur « Enregistrer le niveau »";

/// The platform model: questions on the platform are played here, the rest
/// goes on.
pub struct WithManual {
    others: Arc<dyn LlmProvider>,
}

impl WithManual {
    pub fn new(others: Arc<dyn LlmProvider>) -> Self {
        Self { others }
    }
}

#[async_trait]
impl LlmProvider for WithManual {
    fn id(&self) -> &str {
        self.others.id()
    }

    fn model(&self) -> &str {
        self.others.model()
    }

    async fn complete(&self, request: &LlmRequest) -> Result<LlmResponse, LlmError> {
        let asked = request
            .messages
            .first()
            .is_some_and(|m| played::says(m, ASKED));
        if !asked {
            return self.others.complete(request).await;
        }
        // Read already: the answer, if the manual gave it.
        if let Some(LlmMessage::ToolResults { results }) = request.messages.last() {
            let found = results.iter().any(|result| result.content.contains(READ));
            let answer = if found {
                ANSWER
            } else {
                "Le manuel ne le dit pas."
            };
            return Ok(played::reply(self, answer, Vec::new()));
        }
        let read = LlmToolCall {
            id: format!("manual-{}", uuid::Uuid::new_v4()),
            name: MANUAL_READ.into(),
            input: json!({
                "page": "administration/circuit-validation",
                "section": "Choisir le niveau d’autonomie",
            }),
        };
        Ok(played::reply(self, "", vec![read]))
    }
}
