//! An answer to « Cette réponse vous a-t-elle fait gagner du temps ? »
//! given in a messaging service (ADR-251), common to them: recorded as its
//! person through the same query as the application (ADR-245), only on a
//! request of theirs that came to its end without an action refused,
//! replacing the answer they gave; and what is said when nothing was. Not
//! audited, as in the application: the answer is kept with the request's
//! outcome. A press in Slack (`slack`) or in Teams (`teams`) is taken
//! here; in Telegram, by its bot (`telegram::time_saved`).

mod slack;
mod teams;

use mimorya_core::time_saved::TimeSavedAnswer;
use mimorya_db::repositories::request_outcomes::answer;
use uuid::Uuid;

use crate::app::Services;
use crate::services::access::AuthIdentity;

pub use slack::{SlackTimeSaved, answer_in_slack};
pub use teams::{TeamsTimeSaved, answer_in_teams};

/// Said when the request is not one the person's account may answer: no
/// longer theirs, or no longer kept.
pub(super) const NOT_ANSWERABLE: &str =
    "Cette demande n’attend pas de réponse de votre compte : rien n’a été enregistré.";
/// Said when recording failed.
pub(super) const NOT_RECORDED: &str =
    "Votre réponse n’a pas pu être enregistrée : réessayez plus tard.";

/// Records `given` to the request `run_id` as the answer of `identity`'s
/// person: whether it was, on a request of theirs that came to its end
/// without an action refused.
pub(super) async fn record(
    services: &Services,
    identity: &AuthIdentity,
    run_id: Uuid,
    given: TimeSavedAnswer,
) -> anyhow::Result<bool> {
    let mut tx = services.db.begin(identity.tenant_id).await?;
    let answered = answer(&mut tx, identity.user_id, run_id, given.minutes()).await?;
    tx.commit().await?;
    Ok(answered)
}
