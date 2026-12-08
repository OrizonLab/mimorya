//! An answer to « Cette réponse vous a-t-elle fait gagner du temps ? »
//! given in Teams (ADR-251): the button a linked person pressed on the card
//! of the question under the bot's answer to a request, in their personal
//! conversation with the company's Teams bot, sent by the Bot Framework
//! with the token Microsoft signs (`teams::activities`). Teams sends what
//! the button carries, as the client writes it, and the card it was
//! pressed on, not what the card showed: only a button pressed on the card
//! the platform keeps as the question of the request it names, in that
//! conversation, is taken (`gateway_replies`); any other press is said to
//! be no longer valid. Recorded in the background as that person, once
//! they may act (`person::may_act`). Recorded, the card is written again,
//! the answer given marked on its button; otherwise why nothing was
//! recorded is said in the conversation.

use mimorya_core::gateways::TimeSavedChoice;
use mimorya_core::gateways::teams::{PersonalMessage, TeamsApplication, escaped, time_saved_card};
use mimorya_core::time_saved::TIME_SAVED_QUESTION;
use mimorya_db::repositories::gateway_identities::linked_account;
use mimorya_db::repositories::gateway_replies::time_saved_question_run;
use uuid::Uuid;

use super::{NOT_ANSWERABLE, NOT_RECORDED, record};
use crate::app::Services;
use crate::services::gateways::person::{Act, may_act};
use crate::services::gateways::teams::TEAMS_UNLINKED;

/// What the press of a button the bot did not show there is told.
const STALE: &str = "Ce bouton n’est plus valable : rien n’a été enregistré.";

/// A linked person's press of an answer to whether a request saved them
/// time, on its question's card: to record once Teams is answered.
pub struct TeamsTimeSaved {
    pub tenant_id: Uuid,
    pub gateway_id: Uuid,
    /// The bot's application, to answer with.
    pub app: TeamsApplication,
    pub message: PersonalMessage,
    pub choice: TimeSavedChoice,
}

/// Never the client secret, whatever prints it.
impl std::fmt::Debug for TeamsTimeSaved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TeamsTimeSaved")
            .field("gateway_id", &self.gateway_id)
            .field("run", &self.choice.run_id)
            .finish_non_exhaustive()
    }
}

/// Records what `pressed` answered, as its person, or says why not.
pub async fn answer_in_teams(services: &Services, pressed: TeamsTimeSaved) {
    let gateway = pressed.gateway_id;
    let said = match told(services, &pressed).await {
        // Recorded, its card written again.
        Ok(None) => return,
        Ok(Some(said)) => said,
        Err(error) => {
            let error = format!("{error:#}");
            tracing::warn!(%gateway, %error, "Teams answer to the time saved not recorded");
            NOT_RECORDED.to_owned()
        }
    };
    let message = &pressed.message;
    let to = (
        message.service_url.as_str(),
        message.conversation_id.as_str(),
    );
    let teams = services.gateways.teams();
    if let Err(failure) = teams.send(&pressed.app, to, &escaped(&said)).await {
        let failure = failure.message();
        tracing::warn!(%gateway, %failure, "Teams answer not sent");
    }
}

/// Why nothing was recorded of `pressed`, if nothing was: recorded once
/// its person may act, on the card of the question of the request it
/// names, a request theirs to answer.
async fn told(services: &Services, pressed: &TeamsTimeSaved) -> anyhow::Result<Option<String>> {
    let (tenant_id, gateway_id) = (pressed.tenant_id, pressed.gateway_id);
    let message = &pressed.message;
    let mut tx = services.db.begin(tenant_id).await?;
    let account = linked_account(&mut tx, gateway_id, &message.person.aad_object_id).await?;
    let question = match &message.reply_to_id {
        Some(card) => {
            let chat = message.conversation_id.as_str();
            time_saved_question_run(&mut tx, gateway_id, chat, card).await?
        }
        None => None,
    };
    tx.commit().await?;
    let Some(account) = account else {
        return Ok(Some(TEAMS_UNLINKED.to_owned()));
    };
    let identity = match may_act(services, tenant_id, &account, Act::Answer).await? {
        Ok(identity) => identity,
        Err(refusal) => return Ok(Some(refusal)),
    };
    // A button of the bot's own card of that request's question, there.
    let choice = pressed.choice;
    if question != Some(choice.run_id) {
        return Ok(Some(STALE.to_owned()));
    }
    if !record(services, &identity, choice.run_id, choice.answer).await? {
        return Ok(Some(NOT_ANSWERABLE.to_owned()));
    }
    // Recorded: a failure to show it is no reason to say otherwise.
    let card = time_saved_card(choice.run_id, Some(choice.answer));
    let to = (
        message.service_url.as_str(),
        message.conversation_id.as_str(),
    );
    // Pressed on it: the card the message answers.
    let activity = message.reply_to_id.as_deref().unwrap_or_default();
    let written = (escaped(TIME_SAVED_QUESTION), card);
    let teams = services.gateways.teams();
    let rewritten = (teams.update_card(&pressed.app, to, activity, (&written.0, &written.1))).await;
    if let Err(failure) = rewritten {
        let failure = failure.message();
        tracing::warn!(%gateway_id, %failure, "Teams question not written again");
    }
    Ok(None)
}
