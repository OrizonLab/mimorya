//! The controller's contact details in its own register (ADR-255): once the
//! operator recorded them, the company reads them there and no longer has
//! them to complete; never another company's, and none once the operator
//! removed them. Only who reads the register reads them: a member is
//! refused without a word of them.

use crate::support;

use axum::http::StatusCode;
use mimorya_api::services::provisioning::{clear_controller_contact, set_controller_contact};
use mimorya_core::demo::{tenant, user};
use mimorya_core::processing_register::ContactInput;
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::companies;
use support::operator_register::input;
use support::processing_register::{REGISTER, lines, read, start};

/// The item of « À compléter » the contact details stand in for.
const TO_COMPLETE: &str = "Coordonnées du responsable du traitement";

/// Néo's contact details, as its operator would record them.
fn neo() -> ContactInput {
    ContactInput {
        legal_name: "Néo Maintenance SAS".into(),
        address: "12 avenue des Chaudières, 69003 Lyon".into(),
        contact: "rgpd@neo-maintenance.example".into(),
        representative: None,
        protection_officer: Some("Camille Roux, dpo@neo-maintenance.example".into()),
    }
}

/// Whether the register still asks the company for its contact details:
/// then first of what it completes.
fn asks_for_them(register: &Value) -> bool {
    let items = lines(&register["toComplete"]);
    let asked = items.iter().any(|item| item.starts_with(TO_COMPLETE));
    assert_eq!(asked, items[0].starts_with(TO_COMPLETE), "{items:?}");
    asked
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_company_reads_the_contact_recorded_for_it_and_never_another_s() {
    let api = start().await;
    let db = &api.app.services.db;
    let acme = companies::create(&api, "acme-contact", "jeanne@acme-contact.example").await;
    set_controller_contact(db, "acme-contact", input())
        .await
        .unwrap();
    let paul = api.sign_in(user::PAUL).await;

    // Acme's recorded, Néo's not: Néo still completes its own, and reads
    // nothing of Acme's.
    let register = read(&paul).await;
    assert_eq!(register["contact"], Value::Null);
    assert!(asks_for_them(&register));
    assert!(!register.to_string().contains("Acme"), "{register}");

    // Recorded for Néo: read as recorded, no longer to complete.
    set_controller_contact(db, tenant::SLUG, neo())
        .await
        .unwrap();
    let register = read(&paul).await;
    assert_eq!(
        register["contact"],
        json!({
            "legalName": "Néo Maintenance SAS",
            "address": "12 avenue des Chaudières, 69003 Lyon",
            "contact": "rgpd@neo-maintenance.example",
            "representative": null,
            "protectionOfficer": "Camille Roux, dpo@neo-maintenance.example",
        })
    );
    assert!(!asks_for_them(&register));
    assert!(!register.to_string().contains("Acme"), "{register}");

    // Acme's administrator reads Acme's, nothing of Néo's.
    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api
        .sign_in_with("jeanne@acme-contact.example", INVITED_PASSWORD)
        .await;
    let theirs = read(&jeanne).await;
    assert_eq!(theirs["contact"]["legalName"], "Acme Industrie SAS");
    assert!(!asks_for_them(&theirs));
    assert!(!theirs.to_string().contains("Néo"), "{theirs}");

    // A member reads no register, and none of its details.
    let marc = api.sign_in(user::MARC).await;
    let refused = marc.get(REGISTER).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert!(!refused.text().contains("rgpd@"), "{}", refused.text());

    // Removed by the operator: to complete again.
    assert!(clear_controller_contact(db, tenant::SLUG).await.unwrap());
    let register = read(&paul).await;
    assert_eq!(register["contact"], Value::Null);
    assert!(asks_for_them(&register));
}
