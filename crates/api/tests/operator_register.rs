//! The operator's record as processor (RGPD art. 30, 2, ADR-244): drawn for
//! every company, in the order of their slugs, or for the one a slug names,
//! each from its own settings with the contact details recorded for it,
//! which no other company's record ever holds; the operator's command,
//! building its services from the configuration, draws the same, a
//! company's own key opened, and is refused without the master key. The
//! details are recorded and
//! removed by the operator, audited without what they say; another
//! company's transaction neither reads nor writes them. An unknown slug is
//! refused.

use crate::support;

use axum::http::StatusCode;
use mimorya_api::services::provisioning::{
    CompanyStatusChange, change_company_status, clear_controller_contact, processor_register_with,
    set_controller_contact,
};
use mimorya_core::ErrorCode;
use mimorya_core::demo::{tenant, user};
use mimorya_core::processing_register::{ChosenBy, ControllerContact};
use mimorya_db::repositories::controller_contacts::{
    NewControllerContact, controller_contact, delete_controller_contact, put_controller_contact,
};
use serde_json::json;
use support::companies::{create, supplied};
use support::embeddings::ENDPOINT;
use support::llm::API_KEY;
use support::operator_register::{audited, draw, input, of, refusal};
use support::processing_register::start;

const SLUG: &str = "acme-exploitant";
const REPLACED: &str = "acme-coordonnees";
const GUARDED: &str = "acme-gardee";
const COMMAND: &str = "acme-commande";

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_company_is_drawn_with_the_contact_recorded_for_it_and_none_other() {
    let api = start().await;
    let acme = create(&api, SLUG, "jeanne@acme-exploitant.example").await;
    supplied(SLUG).await;
    let set = set_controller_contact(&api.app.services.db, &format!(" {SLUG} "), input()).await;
    assert_eq!(set.unwrap(), acme.tenant_id);

    let records = draw(&api, None).await.unwrap();
    let slugs: Vec<&str> = records.iter().map(|record| record.slug.as_str()).collect();
    let mut sorted = slugs.clone();
    sorted.sort_unstable();
    assert_eq!(slugs, sorted);
    let record = &of(&records, SLUG).record;
    assert_eq!(record.controller, "Acme Industrie");
    assert_eq!(
        record.contact,
        Some(ControllerContact::checked(input()).unwrap())
    );
    assert!(record.categories.contains(&"Comptes et connexion"));
    assert!(!record.measures.is_empty());
    // The operator's model on its key: a service it supplies, and a
    // transfer outside the Union.
    let supplied: Vec<(&str, ChosenBy)> = record
        .supplied
        .iter()
        .map(|r| (r.name.as_str(), r.chosen_by))
        .collect();
    assert!(
        supplied.contains(&("Anthropic", ChosenBy::Operator)),
        "{supplied:?}"
    );
    assert!(record.transfers.iter().any(|r| r.name == "Anthropic"));

    // Néo's record holds nothing of Acme's.
    let neo = of(&records, tenant::SLUG);
    assert!(!neo.suspended);
    assert_eq!(neo.record.contact, None);
    let told = format!("{:?}", neo.record);
    assert!(
        !told.contains("Acme") && !told.contains("acme.example"),
        "{told}"
    );

    // One company alone, by its slug, suspended: drawn all the same.
    change_company_status(&api.app.services.db, SLUG, CompanyStatusChange::Suspend)
        .await
        .unwrap();
    let alone = draw(&api, Some(SLUG)).await.unwrap();
    assert_eq!(alone.len(), 1);
    assert!(alone[0].suspended);
    assert_eq!(alone[0].record.contact, record.contact);

    let unknown = refusal(draw(&api, Some("inconnue")).await);
    assert_eq!(unknown.code, ErrorCode::NotFound);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_operator_s_command_draws_what_the_application_draws() {
    let api = start().await;
    let services = &api.app.services;
    create(&api, COMMAND, "jeanne@acme-commande.example").await;
    supplied(COMMAND).await;
    set_controller_contact(&services.db, COMMAND, input())
        .await
        .unwrap();

    // Its services built from the configuration alone, as from the
    // command line: the operator's model on its key is named all the same.
    let command = processor_register_with(&services.db, &services.config, Some(COMMAND))
        .await
        .unwrap();
    let application = draw(&api, Some(COMMAND)).await.unwrap();
    assert_eq!(command.len(), 1);
    assert_eq!(command[0].slug, COMMAND);
    assert_eq!(command[0].record, application[0].record);
    let record = &command[0].record;
    assert!(
        record
            .supplied
            .iter()
            .any(|r| r.name == "Anthropic" && r.chosen_by == ChosenBy::Operator),
        "{:?}",
        record.supplied
    );
    assert!(record.transfers.iter().any(|r| r.name == "Anthropic"));

    let all = processor_register_with(&services.db, &services.config, None)
        .await
        .unwrap();
    assert!(all.iter().any(|company| company.slug == tenant::SLUG));
    let unknown = processor_register_with(&services.db, &services.config, Some("inconnue")).await;
    assert_eq!(refusal(unknown).code, ErrorCode::NotFound);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_command_opens_each_company_s_own_choices_and_refuses_without_the_master_key() {
    let api = start().await;
    let services = &api.app.services;
    // Néo's own models: Anthropic on its key, embeddings at the endpoint
    // the operator lists.
    let paul = api.sign_in(user::PAUL).await;
    let own = json!({ "provider": "anthropic", "model": "claude-opus-5-5", "apiKey": API_KEY });
    assert_eq!(paul.put("/admin/llm", own).await.status, StatusCode::OK);
    let embeddings = json!({ "provider": "ollama", "model": "concepts", "baseUrl": ENDPOINT });
    let saved = paul.put("/admin/embedding", embeddings).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());

    let command = processor_register_with(&services.db, &services.config, Some(tenant::SLUG))
        .await
        .unwrap();
    let application = draw(&api, Some(tenant::SLUG)).await.unwrap();
    assert_eq!(command[0].record, application[0].record);
    let record = &command[0].record;
    assert!(
        record
            .transfers
            .iter()
            .any(|r| r.name == "Anthropic" && r.chosen_by == ChosenBy::Company),
        "{:?}",
        record.transfers
    );
    let listed = "Serveur de modèles désigné par l’exploitant (embeddings.test), API Ollama";
    assert!(
        record
            .supplied
            .iter()
            .any(|r| r.name == listed && r.chosen_by == ChosenBy::Company),
        "{:?}",
        record.supplied
    );

    // Without the master key, Néo's own key would not open and its
    // transfer would be left out: no register is drawn.
    let mut keyless = services.config.clone();
    keyless.secrets = None;
    for slug in [Some(tenant::SLUG), None] {
        let refused = refusal(processor_register_with(&services.db, &keyless, slug).await);
        assert_eq!(refused.code, ErrorCode::Validation);
        assert!(
            refused.message.contains("MIMORYA_MASTER_KEY"),
            "{refused:?}"
        );
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_contact_is_recorded_replaced_and_removed_audited_without_what_it_says() {
    let api = start().await;
    let db = &api.app.services.db;
    let acme = create(&api, REPLACED, "jeanne@acme-coordonnees.example").await;

    let mut typed = input();
    typed.legal_name = "\u{0}".into();
    let invalid = refusal(set_controller_contact(db, REPLACED, typed).await);
    assert_eq!(invalid.code, ErrorCode::Validation);
    for unknown in [
        refusal(set_controller_contact(db, "inconnue", input()).await),
        refusal(clear_controller_contact(db, "inconnue").await),
    ] {
        assert_eq!(unknown.message, "Aucune entreprise ne porte ce sigle");
    }
    assert!(
        audited(&api, acme.tenant_id, "controller_contact.set")
            .await
            .is_empty()
    );

    set_controller_contact(db, REPLACED, input()).await.unwrap();
    let mut replaced = input();
    replaced.protection_officer = None;
    replaced.representative = Some("Acme Europe GmbH".into());
    set_controller_contact(db, REPLACED, replaced.clone())
        .await
        .unwrap();
    let drawn = draw(&api, Some(REPLACED)).await.unwrap();
    assert_eq!(
        drawn[0].record.contact,
        Some(ControllerContact::checked(replaced).unwrap())
    );
    let entries = audited(&api, acme.tenant_id, "controller_contact.set").await;
    assert_eq!(
        entries,
        [
            json!({ "representative": false, "protectionOfficer": true }),
            json!({ "representative": true, "protectionOfficer": false }),
        ]
    );

    assert!(clear_controller_contact(db, REPLACED).await.unwrap());
    assert!(!clear_controller_contact(db, REPLACED).await.unwrap());
    let cleared = audited(&api, acme.tenant_id, "controller_contact.cleared").await;
    assert_eq!(cleared, [json!({})]);
    assert_eq!(
        draw(&api, Some(REPLACED)).await.unwrap()[0].record.contact,
        None
    );

    // What the entries say, all of them: none of the details.
    let mut tx = db.begin(acme.tenant_id).await.unwrap();
    let logged: Vec<String> =
        sqlx::query_scalar("select coalesce(reason, '') || metadata::text from audit_log")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    tx.commit().await.unwrap();
    for detail in [
        "Acme Industrie SAS",
        "rue de la Paix",
        "rgpd@",
        "Dubois",
        "GmbH",
    ] {
        assert!(
            logged.iter().all(|entry| !entry.contains(detail)),
            "{detail}"
        );
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn another_company_neither_reads_nor_writes_a_contact() {
    let api = start().await;
    let db = &api.app.services.db;
    let acme = create(&api, GUARDED, "jeanne@acme-gardee.example").await;
    set_controller_contact(db, GUARDED, input()).await.unwrap();

    let mut neo = db.begin(tenant::ID).await.unwrap();
    assert_eq!(controller_contact(&mut neo).await.unwrap(), None);
    assert!(!delete_controller_contact(&mut neo).await.unwrap());
    neo.commit().await.unwrap();

    // Written for Acme from Néo's transaction: refused by the row-level
    // security, Acme's details unchanged.
    let mut neo = db.begin(tenant::ID).await.unwrap();
    let forged = NewControllerContact {
        legal_name: "Usurpateur",
        address: "Ailleurs",
        contact: "usurpateur@example.com",
        representative: None,
        protection_officer: None,
    };
    let written = put_controller_contact(&mut neo, acme.tenant_id, &forged).await;
    assert!(written.is_err());
    drop(neo);

    let mut tx = db.begin(acme.tenant_id).await.unwrap();
    let kept = controller_contact(&mut tx).await.unwrap().unwrap();
    tx.commit().await.unwrap();
    assert_eq!(kept.legal_name, "Acme Industrie SAS");
}
