//! What Slack sends to a company's gateway (ADR-125), before any session:
//! the request names its gateway, then proves itself by its signature,
//! checked with the gateway's signing secret, within five minutes. An
//! unknown gateway, a request not signed by its application, and a gateway
//! whose secret this server cannot open answer alike. Once signed: the
//! address check is answered with its challenge; an event of another
//! workspace, of a paused gateway, or already taken (Slack sends it again
//! when it was not answered in time) is taken and ignored. A person's own
//! message to the application is answered: from someone who has not linked
//! their Slack identity, with a link to do so (`link`); from a linked
//! person, in a conversation of theirs (`conversations`, ADR-127). What a
//! message says is never logged nor audited. A press of one of the
//! application's buttons, which Slack sends form-encoded to the same
//! address, signed alike, is a validation given in Slack (`choices`,
//! ADR-129).

use chrono::{DateTime, Utc};
use mimorya_core::gateways::GatewayKind;
use mimorya_core::gateways::slack::{DirectMessage, Envelope, direct_message, is_event, verify};
use mimorya_db::repositories::gateway_identities::find_gateway_identity;
use mimorya_db::repositories::gateways::{
    GatewayRow, gateway_tenant, get_gateway, take_gateway_event,
};
use uuid::Uuid;

use super::choices::PersonChoice;
use super::time_saved::SlackTimeSaved;
use super::{GatewayService, bot_token_name, signing_secret_name};

/// The longest challenge sent back: Slack's are a few dozen characters.
const MAX_CHALLENGE_CHARS: usize = 256;

/// The headers Slack signs its requests with, and how their body is
/// written: JSON for events, form-encoded for a button pressed.
#[derive(Debug, Clone, Copy, Default)]
pub struct SlackHeaders<'a> {
    pub timestamp: Option<&'a str>,
    pub signature: Option<&'a str>,
    pub content_type: Option<&'a str>,
}

impl SlackHeaders<'_> {
    fn form_encoded(&self) -> bool {
        self.content_type
            .is_some_and(|t| t.starts_with("application/x-www-form-urlencoded"))
    }
}

/// A linked person's own message to the application (ADR-127): to answer
/// in a conversation of theirs, once the event is answered.
pub struct PersonMessage {
    pub tenant_id: Uuid,
    pub gateway: GatewayRow,
    pub message: DirectMessage,
    /// The bot's token, to answer with.
    pub token: String,
}

/// Never the token nor the message, whatever prints it.
impl std::fmt::Debug for PersonMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersonMessage")
            .field("gateway", &self.gateway.id)
            .finish_non_exhaustive()
    }
}

/// What became of a request Slack sent.
#[derive(Debug)]
pub enum EventOutcome {
    /// Not the gateway's application's: unknown gateway, signature missing,
    /// wrong or too old, or a secret this server cannot open, alike.
    Unknown,
    /// Signed, but not what Slack sends.
    Unreadable,
    /// The address check: its challenge, sent back.
    Challenge(String),
    /// Taken: acted upon, or ignored.
    Taken,
    /// Taken: a linked person's message, to answer.
    Message(Box<PersonMessage>),
    /// Taken: a validation button pressed, to decide (ADR-129).
    Choice(Box<PersonChoice>),
    /// Taken: an answer to whether a request saved the person time
    /// pressed, to record (ADR-251).
    TimeSaved(Box<SlackTimeSaved>),
}

impl GatewayService {
    /// Takes what Slack sent to the gateway `gateway_id`, received at `now`.
    pub async fn receive_slack(
        &self,
        gateway_id: Uuid,
        headers: SlackHeaders<'_>,
        body: &[u8],
        now: DateTime<Utc>,
    ) -> anyhow::Result<EventOutcome> {
        let kind = GatewayKind::Slack.as_str();
        let Some(tenant_id) = gateway_tenant(self.db.pool(), gateway_id, kind).await? else {
            return Ok(EventOutcome::Unknown);
        };
        let mut tx = self.db.begin(tenant_id).await?;
        let Some(gateway) = get_gateway(&mut tx, gateway_id).await? else {
            return Ok(EventOutcome::Unknown);
        };
        let secret_name = signing_secret_name(gateway_id);
        let Some(secret) = self.secret(&mut tx, tenant_id, &secret_name).await? else {
            // No master key, or another one: told the operator, answered to
            // the sender as an unknown gateway (Slack sends it again later).
            tracing::warn!(gateway = %gateway_id, "Slack gateway's signing secret unreadable");
            return Ok(EventOutcome::Unknown);
        };
        let signed = verify(
            &secret,
            headers.timestamp,
            headers.signature,
            body,
            now.timestamp(),
        );
        if signed.is_err() {
            return Ok(EventOutcome::Unknown);
        }
        if headers.form_encoded() {
            tx.commit().await?;
            return self.take_choice(tenant_id, gateway, body).await;
        }
        let Ok(envelope) = serde_json::from_slice::<Envelope>(body) else {
            return Ok(EventOutcome::Unreadable);
        };
        let (team_id, event_id, event) = match envelope {
            Envelope::UrlVerification { challenge } => {
                let sendable = !challenge.is_empty()
                    && challenge.chars().count() <= MAX_CHALLENGE_CHARS
                    && challenge.chars().all(|c| c.is_ascii_graphic());
                return Ok(if sendable {
                    EventOutcome::Challenge(challenge)
                } else {
                    EventOutcome::Unreadable
                });
            }
            Envelope::Other => return Ok(EventOutcome::Taken),
            Envelope::EventCallback {
                team_id,
                event_id,
                event,
            } => (team_id, event_id, event),
        };
        // Signed by the application, yet of another workspace (one it was
        // installed in since): never taken for the company's.
        if !gateway.enabled || team_id != gateway.workspace_id || !is_event(&event_id) {
            return Ok(EventOutcome::Taken);
        }
        if !take_gateway_event(&mut tx, tenant_id, gateway_id, &event_id).await? {
            return Ok(EventOutcome::Taken);
        }
        let Some(message) = direct_message(&event, &gateway.bot_user_id) else {
            tx.commit().await?;
            return Ok(EventOutcome::Taken);
        };
        let linked = find_gateway_identity(&mut tx, gateway_id, &message.person)
            .await?
            .is_some();
        let token = self
            .secret(&mut tx, tenant_id, &bot_token_name(gateway_id))
            .await?;
        tx.commit().await?;
        let Some(token) = token else {
            tracing::warn!(gateway = %gateway_id, "Slack gateway's bot token unreadable");
            return Ok(EventOutcome::Taken);
        };
        if linked {
            return Ok(EventOutcome::Message(Box::new(PersonMessage {
                tenant_id,
                gateway,
                message,
                token,
            })));
        }
        self.offer_link(tenant_id, gateway_id, token, message, now)?;
        Ok(EventOutcome::Taken)
    }
}
