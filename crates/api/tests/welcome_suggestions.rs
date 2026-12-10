//! The conversations' welcome (ADR-236): whoever may converse is suggested
//! the requests of the company's active skills added from the catalogue, in
//! the catalogue's order. A skill the company wrote, or one not active,
//! suggests nothing; neither does a skill the agent may not read for the
//! person on the web, though the person may, nor another company's. Only
//! who may converse reads the welcome.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{role, user};
use mimorya_core::skill_catalog::SkillCatalog;
use mimorya_db::testing::OTHER_TENANT_ID;
use serde_json::{Value, json};
use support::accounts::{activate, assignment_of, create_account};
use support::{Client, TestApi};

const WELCOME: &str = "/welcome";
const SKILLS: &str = "/admin/skills";

/// The skills `client`'s welcome suggests, by name.
async fn suggested(client: &Client<'_>) -> Vec<String> {
    let welcome = client.get(WELCOME).await;
    assert_eq!(welcome.status, StatusCode::OK, "{}", welcome.text());
    welcome.json()["suggestions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["skill"].as_str().unwrap().to_owned())
        .collect()
}

/// Adds the catalogue's skill `name` of `pack`; its identifier.
async fn add(paul: &Client<'_>, pack: &str, name: &str) -> String {
    let added = paul
        .post(
            "/admin/skill-catalog/additions",
            json!({ "pack": pack, "skill": name }),
        )
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    added.json()["id"].as_str().unwrap().to_owned()
}

/// Retires then deletes the company's skill `id`.
async fn remove(paul: &Client<'_>, id: &str) {
    paul.delete(&format!("{SKILLS}/{id}/activation")).await;
    let deleted = paul.delete(&format!("{SKILLS}/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

/// A new account holding only a role of `permissions`, company-wide, its
/// base role taken away.
async fn holding_only<'a>(
    api: &'a TestApi,
    paul: &Client<'_>,
    login: &str,
    permissions: &[&str],
) -> Client<'a> {
    let made = paul
        .post(
            "/admin/roles",
            json!({ "name": format!("Rôle {login}"), "description": "Rôle de test", "permissions": permissions }),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.text());
    let mut account = create_account(paul, login).await;
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", account.id),
            json!({ "roleId": made.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let base = assignment_of(paul, account.id, role::MEMBER).await;
    let revoked = paul.delete(&format!("/admin/assignments/{base}")).await;
    assert_eq!(revoked.status, StatusCode::OK, "{}", revoked.text());
    activate(api, &mut account).await
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_welcome_suggests_the_active_skills_added_from_the_catalogue() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    assert_eq!(suggested(&marc).await, Vec::<String>::new());

    let report = add(&paul, "btp-maintenance", "rapport-intervention").await;
    let synthesis = add(&paul, "tous-metiers", "synthese-document").await;
    // A skill the company wrote, active, suggests nothing.
    let own = paul
        .post(
            SKILLS,
            json!({
                "name": "procedure-maison",
                "description": "Notre propre procédure d’accueil.",
                "content": "1. Accueillir.",
            }),
        )
        .await;
    let own = own.json()["id"].as_str().unwrap().to_owned();
    let on = paul
        .put(
            &format!("{SKILLS}/{own}/activation"),
            json!({ "version": 1 }),
        )
        .await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.text());

    // In the catalogue's order, each with the catalogue's suggestion.
    let welcome = marc.get(WELCOME).await.json();
    let catalog = SkillCatalog::builtin();
    let text = |pack: &str, name: &str| catalog.find(pack, name).unwrap().1.suggestion.clone();
    assert_eq!(
        welcome,
        json!({ "suggestions": [
            { "skill": "synthese-document", "text": text("tous-metiers", "synthese-document") },
            { "skill": "rapport-intervention", "text": text("btp-maintenance", "rapport-intervention") },
        ] })
    );

    // Retired, it suggests nothing more.
    let off = paul
        .delete(&format!("{SKILLS}/{synthesis}/activation"))
        .await;
    assert_eq!(off.status, StatusCode::OK, "{}", off.text());
    assert_eq!(suggested(&marc).await, ["rapport-intervention"]);
    for id in [report, synthesis, own] {
        remove(&paul, &id).await;
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn no_skill_is_suggested_to_whom_the_agent_may_not_read_them_for() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let id = add(&paul, "tous-metiers", "compte-rendu-reunion").await;
    // An account that may converse, but not have the agent read skills.
    let newcomer = holding_only(&api, &paul, "accueil.sans.competences", &["agent:use"]).await;

    assert_eq!(suggested(&newcomer).await, Vec::<String>::new());
    let marc = api.sign_in(user::MARC).await;
    assert_eq!(suggested(&marc).await, ["compte-rendu-reunion"]);
    remove(&paul, &id).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_agent_s_right_on_the_web_is_asked_not_the_person_s() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let id = add(&paul, "tous-metiers", "synthese-document").await;
    assert_eq!(suggested(&marc).await, ["synthese-document"]);
    // Marc reads the skills himself; the refusal holds for his assistant
    // alone, then for his assistant on the web alone.
    for (attribute, value) in [("context.actorType", "agent"), ("context.channel", "web")] {
        let refusal = json!({
            "description": "Politique de test",
            "permissions": ["skill:read"],
            "condition": { "op": "eq", "left": { "attr": attribute },
                           "right": { "value": value } },
        });
        let created = paul.post("/admin/policies", refusal).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
        let policy = created.json()["id"].as_str().unwrap().to_owned();
        assert_eq!(suggested(&marc).await, Vec::<String>::new(), "{attribute}");
        let removed = paul.delete(&format!("/admin/policies/{policy}")).await;
        assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
        assert_eq!(suggested(&marc).await, ["synthese-document"], "{attribute}");
    }
    remove(&paul, &id).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_who_may_converse_reads_the_welcome() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let id = add(&paul, "tous-metiers", "reponse-email-client").await;
    // An account that may have the agent read skills, but not converse.
    let reader = holding_only(&api, &paul, "accueil.sans.conversation", &["skill:read"]).await;
    let refused = reader.get(WELCOME).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    assert!(!refused.text().contains("reponse-email-client"));
    remove(&paul, &id).await;
    let anonymous = api.anonymous().get(WELCOME).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn another_company_s_skills_suggest_nothing_here() {
    let api = TestApi::start().await;
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    sqlx::query(
        "insert into skills (tenant_id, name, description, status, catalog_pack) \
         values ($1, 'synthese-document', 'Celle d’une autre entreprise.', 'active', \
         'tous-metiers')",
    )
    .bind(OTHER_TENANT_ID)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let marc = api.sign_in(user::MARC).await;
    let welcome: Value = marc.get(WELCOME).await.json();
    assert_eq!(welcome, json!({ "suggestions": [] }));
}
