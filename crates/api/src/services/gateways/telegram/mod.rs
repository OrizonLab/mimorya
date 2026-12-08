//! The company's Telegram bot as its gateway (ADR-133): the updates
//! Telegram sends it, proven by the webhook's secret alone (`updates`), and
//! the link a person makes between their Telegram account and theirs: a
//! code asked for in their session, sent back by Telegram from their
//! private chat with the bot, accepted there by whoever the bot told whose
//! account it links (`answers`), confirmed in their session again (`link`).
//! A linked person's words are then answered by the agent in a
//! conversation of theirs (`conversations`, ADR-135), and the run's end or
//! pause written in their chat (`reply_text`, by `replies`); what awaits
//! their own validation there is validated with the buttons under the
//! pause (`choices`, ADR-136). A manager, or whom they named to stand in
//! for them, linked there is told in their chat of the requests awaiting
//! them (`approver_text`, by `approver_notices`, ADR-137), decided with the
//! same buttons. What the bot writes of itself there, an answer or a
//! notice, is written alike (`chat`); a message with buttons is kept
//! (`kept`), to be written again once some of its actions are settled
//! (`rewrite`, `settled_text`, ADR-148). The answer to a request that came
//! to its end asks whether it saved the person time; the button they press
//! records their answer (`time_saved`, ADR-251).

mod answers;
mod approver_text;
mod chat;
mod choices;
mod conversations;
mod kept;
mod link;
mod reply_text;
mod rewrite;
mod settled_text;
mod texts;
mod time_saved;
mod updates;

pub(super) use approver_text::approver_notice;
pub(super) use chat::{BotChat, after_failure, write_in_chat};
pub use choices::{TelegramChoice, decide_in_telegram};
pub use conversations::converse_in_telegram;
pub(super) use kept::{WrittenMessage, keep_message};
pub use link::{PendingLink, TelegramLinkCode};
pub(super) use reply_text::{Pause, asking, reply_text};
pub use time_saved::{TelegramTimeSaved, answer_in_telegram};
pub use updates::{ChatMessage, UpdateOutcome};
