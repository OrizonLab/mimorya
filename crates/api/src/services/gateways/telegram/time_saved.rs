//! An answer to « Cette réponse vous a-t-elle fait gagner du temps ? »
//! given in Telegram (ADR-251): the button a linked person pressed under
//! the bot's answer to a request in their private chat with it, sent by
//! Telegram with the webhook's secret. Only a button the bot showed under
//! its own message there is taken (`choices::take_press`). Answered to
//! Telegram at once, then recorded in the background as that person, once
//! they may act (`person::may_act`), as in Slack (`gateways::time_saved`).
//! The press is answered briefly, and the answer given marked on its
//! button; why nothing was recorded is said in answer to the message.

use mimorya_core::gateways::TimeSavedChoice;
use mimorya_core::gateways::telegram::{ButtonPress, time_saved_keyboard};
use mimorya_db::repositories::gateway_identities::linked_account;
use uuid::Uuid;

use super::texts;
use crate::app::Services;
use crate::services::gateways::person::{Act, may_act};
use crate::services::gateways::time_saved::{NOT_ANSWERABLE, NOT_RECORDED, record};

/// What a recorded answer is answered.
const RECORDED: &str = "Réponse enregistrée, merci.";
/// What a press that recorded nothing is answered, its reason said apart.
const NOTHING_RECORDED: &str = "Rien n’a été enregistré.";

/// A linked person's press of an answer to whether a request saved them
/// time: to record once Telegram is answered.
pub struct TelegramTimeSaved {
    pub tenant_id: Uuid,
    pub gateway_id: Uuid,
    pub press: ButtonPress,
    pub choice: TimeSavedChoice,
    /// The bot's token, to answer with.
    pub token: String,
}

/// Never the token, whatever prints it.
impl std::fmt::Debug for TelegramTimeSaved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelegramTimeSaved")
            .field("gateway_id", &self.gateway_id)
            .field("run", &self.choice.run_id)
            .finish_non_exhaustive()
    }
}

/// What became of a press.
enum Told {
    /// Recorded: its button is marked.
    Recorded,
    /// Nothing recorded, and why.
    Nothing(String),
}

/// Records what `pressed` answered, as its person, or says why not: the
/// press answered first, then the answer given marked on its button, or
/// why nothing was recorded said in answer to the message.
pub async fn answer_in_telegram(services: &Services, pressed: TelegramTimeSaved) {
    let gateway_id = pressed.gateway_id;
    let told = told(services, &pressed).await.unwrap_or_else(|error| {
        let error = format!("{error:#}");
        tracing::warn!(%gateway_id, %error, "Telegram answer to the time saved not recorded");
        Told::Nothing(NOT_RECORDED.to_owned())
    });
    let telegram = services.gateways.telegram();
    let (press, token) = (&pressed.press, pressed.token.as_str());
    let brief = match told {
        Told::Recorded => RECORDED,
        Told::Nothing(_) => NOTHING_RECORDED,
    };
    if let Err(failure) = telegram
        .answer_press(token, &press.callback_id, brief)
        .await
    {
        let failure = failure.message();
        tracing::warn!(%gateway_id, %failure, "Telegram press not answered");
    }
    // In their private chat, which their identifier names.
    let chat = press.person.id;
    let shown = match told {
        Told::Recorded => {
            let choice = pressed.choice;
            let keyboard = time_saved_keyboard(choice.run_id, Some(choice.answer));
            (telegram.edit_buttons(token, chat, press.message_id, &keyboard)).await
        }
        Told::Nothing(said) => {
            (telegram.reply(token, chat, press.message_id, &said).await).map(drop)
        }
    };
    match shown {
        // Pressed again, its button already marked: as asked.
        Err(failure) if !failure.unchanged() => {
            let failure = failure.message();
            tracing::warn!(%gateway_id, %failure, "Telegram answer to the time saved not shown");
        }
        _ => {}
    }
}

/// What `pressed` is answered: recorded once its person may act and the
/// request is theirs to answer.
async fn told(services: &Services, pressed: &TelegramTimeSaved) -> anyhow::Result<Told> {
    let (tenant_id, gateway_id) = (pressed.tenant_id, pressed.gateway_id);
    let person = pressed.press.person.id.to_string();
    let mut tx = services.db.begin(tenant_id).await?;
    let account = linked_account(&mut tx, gateway_id, &person).await?;
    tx.commit().await?;
    let Some(account) = account else {
        let unlinked = texts::unlinked(&services.gateways.assistant_name);
        return Ok(Told::Nothing(unlinked));
    };
    let identity = match may_act(services, tenant_id, &account, Act::Answer).await? {
        Ok(identity) => identity,
        Err(refusal) => return Ok(Told::Nothing(refusal)),
    };
    let choice = pressed.choice;
    let recorded = record(services, &identity, choice.run_id, choice.answer).await?;
    Ok(if recorded {
        Told::Recorded
    } else {
        Told::Nothing(NOT_ANSWERABLE.to_owned())
    })
}
