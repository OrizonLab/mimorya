//! An end or pause answered in the person's private chat with the
//! company's Telegram bot (ADR-135), where its conversation is held, in the
//! HTML Telegram reads (`telegram::reply_text`); in plain text when
//! Telegram does not read it. A pause shows the actions awaiting the
//! person's own validation that may be given there with their exact
//! parameters and their buttons (ADR-136), as many as one message holds
//! (`shown_in_message`); the others are validated in the application,
//! which shows them whole. Kept, it is written again once some of them
//! are settled (ADR-148). The answer to a request of the person's that
//! came to its end without an action refused asks whether it saved them
//! time, its five answers as buttons under it, the one they gave in the
//! application already marked (ADR-251).

use chrono::{DateTime, Utc};
use mimorya_core::gateways::telegram::{approval_keyboard, shown_in_message, time_saved_keyboard};
use mimorya_core::time_saved::TimeSavedAnswer;
use mimorya_db::repositories::approvals::ApprovalRow;
use mimorya_db::repositories::gateway_cards::CardPlace;
use mimorya_db::repositories::gateway_replies::{ReplyRecord, ReplyTarget};
use uuid::Uuid;

use crate::services::gateways::GatewayService;
use crate::services::gateways::concerned::shown_action;
use crate::services::gateways::telegram::{
    BotChat, Pause, WrittenMessage, after_failure, asking, keep_message, reply_text, write_in_chat,
};

/// Writes the answer to `target`, of the company `tenant_id`, in the
/// person's private chat, with the bot's `token`; `awaiting`, a pause's
/// actions still awaiting a decision. What became of it. A pause written
/// with buttons is kept, to be written again once some of its actions are
/// settled (ADR-148).
pub(super) async fn answer(
    gateways: &GatewayService,
    (tenant_id, target): (Uuid, &ReplyTarget),
    awaiting: &[ApprovalRow],
    token: &str,
    now: DateTime<Utc>,
) -> ReplyRecord {
    // Their identifier, as the database holds it.
    let Ok(chat) = target.channel_id.parse::<i64>() else {
        tracing::warn!(gateway = %target.gateway_id, "Telegram chat unreadable");
        return ReplyRecord::Done("failed");
    };
    let url = gateways.conversation_url(target.conversation_id);
    let own: Vec<&ApprovalRow> = (awaiting.iter())
        .filter(|a| !a.routed_to_manager())
        .collect();
    let shown = shown_in_message(own.iter().map(|a| shown_action(a)));
    let pause = Pause {
        shown: &shown,
        in_application: own.len() - shown.len(),
        managed: awaiting.len() - own.len(),
    };
    let (status, said) = (target.status.as_str(), target.answer.as_deref());
    let paused = status == "awaiting_approval" && !shown.is_empty();
    let asked = asks_time_saved(target);
    let keyboard = if paused {
        Some(approval_keyboard(&shown))
    } else if asked {
        let given = target
            .feedback_minutes
            .and_then(TimeSavedAnswer::of_minutes);
        Some(time_saved_keyboard(target.run_id, given))
    } else {
        None
    };
    let to = BotChat {
        gateway_id: target.gateway_id,
        token,
        chat,
    };
    let text = |markup| {
        let text = reply_text(markup, status, said, &url, pause);
        if asked { asking(text) } else { text }
    };
    match write_in_chat(gateways, to, text, keyboard.as_ref()).await {
        Ok(number) => {
            if paused {
                let written = WrittenMessage {
                    tenant_id,
                    gateway_id: target.gateway_id,
                    chat,
                    number,
                    place: CardPlace::Thread(target.thread_id),
                };
                let ids: Vec<Uuid> = shown.iter().map(|a| a.approval_id).collect();
                let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
                let others = (count(pause.in_application), count(pause.managed));
                keep_message(gateways, written, &ids, others).await;
            }
            ReplyRecord::Done("sent")
        }
        Err(failure) => after_failure(&failure, target.attempts + 1, now),
    }
}

/// Whether the answer to `target` asks if it saved the person time: a
/// request of theirs that came to its end without an action refused, its
/// answer written (ADR-245).
fn asks_time_saved(target: &ReplyTarget) -> bool {
    let answered = (target.answer.as_deref()).is_some_and(|a| !a.trim().is_empty());
    target.status == "completed" && target.answerable && answered
}
