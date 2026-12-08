//! Whether the answer to a request asks « Cette réponse vous a-t-elle
//! fait gagner du temps ? » (ADR-251), alike in each service: under the
//! answer of a request of the conversation's person that came to its end
//! without an action refused (`ReplyTarget::answerable`, ADR-245), its
//! answer written; never under a pause, a failed or stopped request.

use mimorya_db::repositories::gateway_replies::ReplyTarget;

/// Whether the answer to `target` asks if it saved the person time: a
/// request of theirs that came to its end without an action refused, its
/// answer written (ADR-245).
pub(super) fn asks_time_saved(target: &ReplyTarget) -> bool {
    let answered = (target.answer.as_deref()).is_some_and(|a| !a.trim().is_empty());
    target.status == "completed" && target.answerable && answered
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    /// A request of the person's that came to its end without an action
    /// refused, its answer written.
    fn target() -> ReplyTarget {
        ReplyTarget {
            event_id: 1,
            run_id: Uuid::new_v4(),
            status: "completed".to_owned(),
            conversation_id: Uuid::new_v4(),
            thread_id: Uuid::new_v4(),
            gateway_id: Uuid::new_v4(),
            kind: "telegram".to_owned(),
            channel_id: "42".to_owned(),
            thread_ts: String::new(),
            service_url: None,
            gateway_enabled: true,
            bot_user_id: "7".to_owned(),
            workspace_id: String::new(),
            still_linked: true,
            answer: Some("Trois visites demain.".to_owned()),
            answerable: true,
            feedback_minutes: None,
            attempts: 0,
        }
    }

    #[test]
    fn only_a_request_come_to_its_end_with_its_answer_asks() {
        assert!(asks_time_saved(&target()));
        // Failed, stopped, or paused: its answer whatever it says.
        for status in ["failed", "cancelled", "awaiting_approval"] {
            let ended = ReplyTarget {
                status: status.to_owned(),
                ..target()
            };
            assert!(!asks_time_saved(&ended), "{status}");
        }
        // Not one the person answers: another's, or an action refused.
        let refused = ReplyTarget {
            answerable: false,
            ..target()
        };
        assert!(!asks_time_saved(&refused));
        // No answer written, or only blanks.
        for answer in [None, Some(" \n ".to_owned())] {
            let unanswered = ReplyTarget { answer, ..target() };
            assert!(!asks_time_saved(&unanswered));
        }
    }
}
