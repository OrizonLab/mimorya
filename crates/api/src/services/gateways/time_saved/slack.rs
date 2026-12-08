//! An answer to « Cette réponse vous a-t-elle fait gagner du temps ? »
//! given in Slack (ADR-251): the button a linked person pressed under the
//! question, in their request's thread, sent by Slack, signed, to the
//! gateway's own address (`choices::take_choice`). Only a press of a button
//! the question's message shows, as the platform writes them, is taken.
//! Answered to Slack at once, then recorded in the background as that
//! person, once they may act (`person::acting_person`: in their own
//! direct conversation with the application, ADR-131, still theirs, their
//! temporary password replaced, their company active). Recorded, the
//! message is written again, the answer given marked on its button;
//! otherwise why nothing was recorded is said in the thread.

use mimorya_core::gateways::slack::{TimeSavedPress, time_saved_blocks};
use mimorya_core::time_saved::TIME_SAVED_QUESTION;

use super::{NOT_ANSWERABLE, NOT_RECORDED, record};
use crate::app::Services;
use crate::services::gateways::PersonMessage;
use crate::services::gateways::person::{Act, acting_person, say};

/// A linked person's press of an answer to whether a request saved them
/// time: to record once Slack is answered. Never the token, whatever
/// prints it.
pub struct SlackTimeSaved {
    /// Who pressed it and where, as a message of theirs in that thread.
    pub from: PersonMessage,
    pub press: TimeSavedPress,
}

impl std::fmt::Debug for SlackTimeSaved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlackTimeSaved")
            .field("gateway", &self.from.gateway.id)
            .field("run", &self.press.run_id)
            .finish_non_exhaustive()
    }
}

/// Records what `pressed` answered, as its person, or says why not.
pub async fn answer_in_slack(services: &Services, pressed: SlackTimeSaved) {
    if let Err(error) = answer(services, &pressed).await {
        let gateway = pressed.from.gateway.id;
        let error = format!("{error:#}");
        tracing::warn!(%gateway, %error, "Slack answer to the time saved not recorded");
        say(services, &pressed.from, NOT_RECORDED).await;
    }
}

async fn answer(services: &Services, pressed: &SlackTimeSaved) -> anyhow::Result<()> {
    let (from, press) = (&pressed.from, &pressed.press);
    // Why not, said by then.
    let Some(identity) = acting_person(services, from, Act::Answer).await? else {
        return Ok(());
    };
    if !record(services, &identity, press.run_id, press.answer).await? {
        say(services, from, NOT_ANSWERABLE).await;
        return Ok(());
    }
    // Recorded: a failure to show it is no reason to say otherwise.
    let blocks = time_saved_blocks(press.run_id, Some(press.answer));
    let slack = services.gateways.slack();
    let (channel, ts) = (&press.channel, &press.message_ts);
    if let Err(failure) =
        (slack.update(&from.token, channel, ts, TIME_SAVED_QUESTION, &blocks)).await
    {
        let failure = failure.message();
        tracing::warn!(gateway = %from.gateway.id, %failure, "Slack question not updated");
    }
    Ok(())
}
