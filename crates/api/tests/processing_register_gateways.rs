//! A disabled gateway in its company's register (ADR-242): it takes and
//! writes nothing, so no service is named for it, but the identities people
//! linked there and the threads of their conversations stay stored, noted
//! for it as counted, never who, until the last of them is removed; one
//! keeping none is left out. None of it is ever in another company's
//! register.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use mimorya_db::repositories::conversations::create_conversation;
use mimorya_db::repositories::gateway_identities::{NewGatewayIdentity, put_gateway_identity};
use mimorya_db::repositories::gateway_threads::{NewGatewayThread, insert_gateway_thread};
use mimorya_db::repositories::gateways::{NewGateway, create_gateway};
use serde_json::Value;
use sqlx::PgConnection;
use support::accounts::{INVITED_PASSWORD, accept};
use support::companies;
use support::owner::owner_runs;
use support::processing_register::{REGISTER, activity, keys, lines, read, recipients, start};
use uuid::Uuid;

const TEAMS_TENANT: &str = "6f1c3a52-0d4e-4b8a-9c21-3e5f7a9b0c1d";
const TEAMS_BOT: &str = "0b7e9d14-2c3f-4a56-8e71-9d0c2b4a6f83";
const TEAMS_JEANNE: &str = "4a2d8c61-7e9b-4f03-a5c8-1b6e3d9f0a27";

const IDENTITY: &str = "1 identité(s) reliée(s), jusqu’à leur retrait par chacun dans « Mon \
                        compte », la désactivation du compte de chacun ou la suppression de la \
                        passerelle";
const THREAD: &str = "1 fil(s) de conversation, avec l’identifiant de chacun chez le service, \
                      jusqu’à la suppression de leur conversation, l’effacement du compte de \
                      chacun ou la suppression de la passerelle";
const DISABLED: &str = "Passerelle « Ancien Slack Acme » désactivée : aucun message n’est pris \
                        ni écrit ; restent stockés : ";

fn names(register: &Value) -> Vec<String> {
    let recipients = recipients(register, "gateways");
    recipients.into_iter().map(|(name, ..)| name).collect()
}

/// A gateway of `kind`, named as each service names its own.
async fn gateway(
    tx: &mut PgConnection,
    tenant_id: Uuid,
    (kind, name, enabled): (&str, &str, bool),
) -> Uuid {
    let (workspace_id, workspace_name, bot_user_id) = match kind {
        "slack" => ("TACME01", "Acme", "UBOTACME"),
        "telegram" => ("424242", "Bot Acme", "424242"),
        _ => (TEAMS_TENANT, TEAMS_TENANT, TEAMS_BOT),
    };
    let gateway = NewGateway {
        tenant_id,
        kind,
        name,
        enabled,
        workspace_id,
        workspace_name,
        bot_user_id,
        granted_scopes: None,
    };
    create_gateway(tx, gateway).await.unwrap()
}

/// `user_id`'s identity on a gateway of `kind`, as each service proves it.
async fn identity(
    tx: &mut PgConnection,
    (tenant_id, gateway_id, user_id): (Uuid, Uuid, Uuid),
    kind: &str,
    address: &str,
) {
    let (external_id, address, display_name) = match kind {
        "slack" => ("UJEANNE1", Some(address), None),
        "telegram" => ("777001", None, Some("Jeanne")),
        _ => (TEAMS_JEANNE, Some(address), None),
    };
    let identity = NewGatewayIdentity {
        tenant_id,
        gateway_id,
        user_id,
        external_id,
        address,
        display_name,
        conversation: None,
    };
    put_gateway_identity(tx, identity).await.unwrap();
}

/// The Slack thread `user_id`'s conversation is held in on `gateway_id`;
/// the conversation's id.
async fn thread(
    tx: &mut PgConnection,
    (tenant_id, gateway_id, user_id): (Uuid, Uuid, Uuid),
) -> Uuid {
    let conversation = create_conversation(tx, tenant_id, user_id, None)
        .await
        .unwrap();
    let thread = NewGatewayThread {
        tenant_id,
        gateway_id,
        user_id,
        conversation_id: conversation.id,
        external_id: "UJEANNE1",
        channel_id: "DJEANNE1",
        thread_ts: "1700000000.000100",
        service_url: None,
    };
    assert!(insert_gateway_thread(tx, thread).await.unwrap());
    conversation.id
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_disabled_gateway_is_noted_for_what_it_keeps_of_people() {
    let api = start().await;
    let address = "jeanne@acme-passerelles.example";
    let acme = companies::create(&api, "acme-passerelles", address).await;
    let (tenant_id, jeanne_id) = (acme.tenant_id, acme.admin_id);
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    let slack = gateway(&mut tx, tenant_id, ("slack", "Ancien Slack Acme", false)).await;
    gateway(&mut tx, tenant_id, ("telegram", "Bot Acme arrêté", false)).await;
    // Jeanne's Slack identity and the thread of her conversation, kept by
    // the disabled Slack application; the stopped bot keeps no one's.
    let jeanne_ids = (tenant_id, slack, jeanne_id);
    identity(&mut tx, jeanne_ids, "slack", address).await;
    let conversation = thread(&mut tx, jeanne_ids).await;
    tx.commit().await.unwrap();

    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;
    let register = read(&jeanne).await;
    // No service receives anything: the activity stands for what it keeps.
    assert!(names(&register).is_empty(), "{register}");
    let notes = lines(&activity(&register, "gateways")["notes"]);
    assert_eq!(notes, [format!("{DISABLED}{IDENTITY} ; {THREAD}")]);
    // Counted, never who.
    for kept in [
        "UJEANNE1",
        "DJEANNE1",
        "1700000000.000100",
        "Bot Acme arrêté",
    ] {
        assert!(!register.to_string().contains(kept), "{kept}: {register}");
    }

    // None of it counted in another company's register.
    let paul = api.sign_in(user::PAUL).await;
    let neo = paul.get(REGISTER).await.text();
    assert!(!neo.contains("Acme"), "{neo}");

    // Her link removed from « Mon compte », the thread of her conversation
    // still holds her Slack identifier: the activity stays, for it alone.
    let removed = jeanne.delete(&format!("/account/gateways/{slack}")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    let register = read(&jeanne).await;
    let notes = lines(&activity(&register, "gateways")["notes"]);
    assert_eq!(notes, [format!("{DISABLED}{THREAD}")]);

    // Her conversation gone, as retention deletes an idle one, the disabled
    // Slack application keeps no one's: the activity leaves the register.
    owner_runs("delete from conversations where id = $1", &[conversation]).await;
    let register = read(&jeanne).await;
    assert!(
        !keys(&register).contains(&"gateways".to_string()),
        "{register}"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn beside_an_enabled_gateway_only_it_is_named() {
    let api = start().await;
    let address = "jeanne@acme-bots.example";
    let acme = companies::create(&api, "acme-bots", address).await;
    let (tenant_id, jeanne_id) = (acme.tenant_id, acme.admin_id);
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    for (kind, name, enabled) in [
        ("teams", "Teams Acme", true),
        ("telegram", "Bot Acme désactivé", false),
    ] {
        let id = gateway(&mut tx, tenant_id, (kind, name, enabled)).await;
        identity(&mut tx, (tenant_id, id, jeanne_id), kind, address).await;
    }
    tx.commit().await.unwrap();

    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;
    let register = read(&jeanne).await;
    // The enabled one is named; the disabled one only noted, its service
    // receiving nothing; the enabled one's identities need no note.
    assert_eq!(names(&register), ["Microsoft Teams (Bot Framework)"]);
    let notes = lines(&activity(&register, "gateways")["notes"]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("Passerelle « Bot Acme désactivé » désactivée")
            && notes[0].contains("1 identité(s) reliée(s)"),
        "{notes:?}"
    );
}
