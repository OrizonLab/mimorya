//! An end or pause answered in the person's personal conversation with the
//! company's Teams bot (ADR-140), where its conversation is held, in the
//! Markdown Teams reads (`teams::reply_text`), at the Teams service its
//! latest message came from, as the bot's application. A pause shows the
//! actions awaiting the person's own validation that may be given there on
//! a card, with their exact parameters and their buttons (ADR-141), as many
//! as one card holds (`shown_in_card`); the card is kept, with the requests
//! it shows, once Teams took it. The others are validated in the
//! application, which shows them whole. What Teams refuses (the bot blocked
//! or removed, the conversation unknown, the application's secret refused)
//! is not tried again, nor a service that is not Microsoft's; Microsoft
//! unreachable, failing or answered unread (Entra's token), tried again a
//! few times (`teams::written`). The answer to a request of the person's
//! that came to its end without an action refused is followed, once
//! recorded as sent, by the question whether it saved them time, a message
//! of its own whose card shows its five answers as buttons, the one they
//! gave in the application already marked (ADR-251); the card's activity
//! is kept with the answer, so that only its buttons record an answer to
//! that request. The question not written is not tried again: the answer
//! would be written twice.

use chrono::{DateTime, Utc};
use mimorya_core::gateways::ActionState;
use mimorya_core::gateways::teams::{
    CardAction, TeamsApplication, escaped, shown_in_card, time_saved_card, validation_card,
};
use mimorya_core::time_saved::{TIME_SAVED_QUESTION, TimeSavedAnswer};
use mimorya_db::repositories::approvals::ApprovalRow;
use mimorya_db::repositories::gateway_cards::{CardPlace, WrittenCard};
use mimorya_db::repositories::gateway_replies::{
    ReplyRecord, ReplyTarget, record_time_saved_question,
};
use uuid::Uuid;

use super::time_saved::asks_time_saved;
use crate::services::gateways::GatewayService;
use crate::services::gateways::concerned::shown_action;
use crate::services::gateways::teams::{
    TeamsPause, keep_teams_card, teams_after_failure, teams_reply_text,
};

/// Writes the answer to `target`, of the company `tenant_id`, in the
/// person's personal conversation with the bot, whose application's secret
/// is `client_secret`; `awaiting`, a pause's actions still awaiting a
/// decision. What became of it.
pub(super) async fn answer(
    gateways: &GatewayService,
    (tenant_id, target): (Uuid, &ReplyTarget),
    awaiting: &[ApprovalRow],
    client_secret: String,
    now: DateTime<Utc>,
) -> ReplyRecord {
    // A Teams thread always has one (the base requires it).
    let Some(service_url) = target.service_url.as_deref() else {
        tracing::warn!(gateway = %target.gateway_id, "Teams conversation's service unknown");
        return ReplyRecord::Done("failed");
    };
    let own: Vec<&ApprovalRow> = (awaiting.iter())
        .filter(|a| !a.routed_to_manager())
        .collect();
    let paused = target.status == "awaiting_approval";
    let shown = if paused {
        shown_in_card(own.iter().map(|a| shown_action(a)))
    } else {
        Vec::new()
    };
    let pause = TeamsPause {
        shown: shown.len(),
        in_application: own.len() - shown.len(),
        managed: awaiting.len() - own.len(),
    };
    let url = gateways.conversation_url(target.conversation_id);
    let text = teams_reply_text(&target.status, target.answer.as_deref(), &url, pause);
    let app = TeamsApplication {
        app_id: target.bot_user_id.clone(),
        directory_id: target.workspace_id.clone(),
        client_secret,
    };
    let to = (service_url, target.channel_id.as_str());
    let teams = gateways.teams();
    if shown.is_empty() {
        return match teams.send(&app, to, &text).await {
            Ok(()) => ReplyRecord::Done("sent"),
            Err(failure) => teams_after_failure(&failure, target.attempts + 1, now),
        };
    }
    let actions: Vec<CardAction> = (shown.iter())
        .map(|&shown| CardAction {
            shown,
            state: ActionState::Open,
        })
        .collect();
    let ids: Vec<Uuid> = shown.iter().map(|a| a.approval_id).collect();
    let others = (
        i32::try_from(pause.in_application).unwrap_or(i32::MAX),
        i32::try_from(pause.managed).unwrap_or(i32::MAX),
    );
    match teams
        .send_card(&app, to, &text, &validation_card(&actions))
        .await
    {
        Ok(activity) => {
            let written = activity.as_deref().map(|activity_id| WrittenCard {
                tenant_id,
                gateway_id: target.gateway_id,
                chat: &target.channel_id,
                activity_id,
                place: CardPlace::Thread(target.thread_id),
            });
            keep_teams_card(gateways, target.gateway_id, written, &ids, others).await;
            ReplyRecord::Done("sent")
        }
        Err(failure) => teams_after_failure(&failure, target.attempts + 1, now),
    }
}

/// Asks under the answer to `target`, of the company `tenant_id`, once it
/// is recorded as sent, whether the request saved the person time, if it
/// is one that asks (ADR-251), and keeps the activity of its card; not
/// written, only logged.
pub(super) async fn ask_time_saved(
    gateways: &GatewayService,
    (tenant_id, target): (Uuid, &ReplyTarget),
    client_secret: &str,
) {
    let gateway = target.gateway_id;
    let Some(service_url) = target.service_url.as_deref() else {
        return;
    };
    if !asks_time_saved(target) {
        return;
    }
    let app = TeamsApplication {
        app_id: target.bot_user_id.clone(),
        directory_id: target.workspace_id.clone(),
        client_secret: client_secret.to_owned(),
    };
    let given = (target.feedback_minutes).and_then(TimeSavedAnswer::of_minutes);
    let card = time_saved_card(target.run_id, given);
    let to = (service_url, target.channel_id.as_str());
    let text = escaped(TIME_SAVED_QUESTION);
    let activity = match gateways.teams().send_card(&app, to, &text, &card).await {
        Ok(Some(activity)) => activity,
        Ok(None) => {
            tracing::warn!(%gateway, "Teams question not numbered: its buttons record nothing");
            return;
        }
        Err(failure) => {
            let reason = failure.message();
            tracing::warn!(%gateway, %reason, "Teams question of the time saved not written");
            return;
        }
    };
    let kept = async {
        let mut tx = gateways.db.begin(tenant_id).await?;
        record_time_saved_question(&mut tx, target.event_id, &activity).await?;
        tx.commit().await?;
        anyhow::Ok(())
    };
    if let Err(error) = kept.await {
        let error = format!("{error:#}");
        tracing::warn!(%gateway, %error, "Teams question not kept: its buttons record nothing");
    }
}
