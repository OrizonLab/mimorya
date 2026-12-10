//! The platform's catalogue of skills (ADR-233): an administrator holding
//! `skill:manage` on the whole company reads its packs and adds a skill in
//! one click, which becomes the company's own, its first version active and
//! its evaluation cases written, the addition audited without the content.
//! A name the company already uses, a skill the catalogue does not hold and
//! the active skills' limit are refused; another company's skills say
//! nothing of what this one holds; only a company-wide administrator of the
//! skills reaches the catalogue.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, user};
use mimorya_core::skill_catalog::SkillCatalog;
use mimorya_core::skill_rules::MAX_ACTIVE_SKILLS;
use mimorya_db::testing::OTHER_TENANT_ID;
use serde_json::{Value, json};
use support::accounts::{activate, create_partial_admin};
use support::refusals::{entries_since, latest_entry, refusals_since};
use support::{Client, TestApi, TestResponse};

const CATALOG: &str = "/admin/skill-catalog";
const ADDITIONS: &str = "/admin/skill-catalog/additions";
const SKILLS: &str = "/admin/skills";

async fn add(client: &Client<'_>, pack: &str, skill: &str) -> TestResponse {
    client
        .post(ADDITIONS, json!({ "pack": pack, "skill": skill }))
        .await
}

/// The catalogue's skill `name`, as `client` reads it.
async fn listed(client: &Client<'_>, name: &str) -> Value {
    let catalog = client.get(CATALOG).await;
    assert_eq!(catalog.status, StatusCode::OK, "{}", catalog.text());
    catalog.json()["packs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["skills"].as_array().unwrap().clone())
        .find(|s| s["name"] == name)
        .expect("in the catalogue")
}

/// Retires then deletes the company's skill `id`.
async fn remove(paul: &Client<'_>, id: &str) {
    paul.delete(&format!("{SKILLS}/{id}/activation")).await;
    let deleted = paul.delete(&format!("{SKILLS}/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_catalogue_skill_is_added_active_with_its_cases_and_audited() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let packs = paul.get(CATALOG).await.json();
    let titles: Vec<&str> = packs["packs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        titles,
        ["Tous métiers", "BTP et maintenance", "Conseil et services"]
    );
    let catalog = SkillCatalog::builtin();
    let (_, skill) = catalog
        .find("btp-maintenance", "rapport-intervention")
        .unwrap();
    let before = listed(&paul, "rapport-intervention").await;
    assert_eq!(before["held"], Value::Null);
    assert_eq!(before["cases"], 3);
    assert_eq!(before["suggestion"], skill.suggestion);
    let since = latest_entry(&api).await;

    let added = add(&paul, "btp-maintenance", "rapport-intervention").await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    let id = added.json()["id"].as_str().unwrap().to_owned();
    let read = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(read["skill"]["status"], "active");
    assert_eq!(read["skill"]["activeVersion"], 1);
    assert_eq!(read["skill"]["description"], skill.description);
    let version = &read["versions"][0];
    assert_eq!(version["status"], "active");
    assert_eq!(version["content"], skill.content);
    assert_eq!(
        version["changelog"],
        "Version 1 du catalogue « BTP et maintenance »"
    );
    assert_eq!(version["qualityCriteria"], json!(skill.quality_criteria));
    // Its pack and the catalogue's version, kept for the versions to come
    // (ADR-233).
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let kept: (Option<String>, Option<i32>) = sqlx::query_as(
        "select s.catalog_pack, v.catalog_version from skills s \
         join skill_versions v on v.tenant_id = s.tenant_id and v.skill_id = s.id \
         where s.id = $1::uuid",
    )
    .bind(&id)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(kept, (Some("btp-maintenance".into()), Some(1)));
    // Every case of the catalogue, as the cases list them: by name.
    let mut cases: Vec<&str> = read["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    let mut expected: Vec<&str> = skill.cases.iter().map(|c| c.name.as_str()).collect();
    cases.sort_unstable();
    expected.sort_unstable();
    assert_eq!(cases, expected);
    let held = listed(&paul, "rapport-intervention").await["held"].clone();
    assert_eq!(
        held,
        json!({
            "skillId": id,
            "status": "active",
            "fromCatalog": true,
            "catalogVersion": 1,
            "preparedVersion": null,
            "changedActive": false,
        })
    );
    // Audited once, what was added and not what it says.
    let audit = entries_since(&api, since).await;
    assert_eq!(
        audit.matches("skill.added_from_catalog").count(),
        1,
        "{audit}"
    );
    assert!(audit.contains("btp-maintenance"), "{audit}");
    assert!(!audit.contains("Travaux réalisés"), "{audit}");

    // Added once: the second time, its name is taken.
    let again = add(&paul, "btp-maintenance", "rapport-intervention").await;
    assert_eq!(again.status, StatusCode::CONFLICT, "{}", again.text());

    // The company's own from then on: retired, deleted, and offered again.
    remove(&paul, &id).await;
    assert_eq!(
        listed(&paul, "rapport-intervention").await["held"],
        Value::Null
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_name_the_company_uses_is_refused_and_said() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let own = paul
        .post(
            SKILLS,
            json!({
                "name": "relance-paiement",
                "description": "Notre propre façon de relancer un client.",
                "content": "1. Relancer.",
            }),
        )
        .await;
    assert_eq!(own.status, StatusCode::CREATED, "{}", own.text());
    let id = own.json()["id"].as_str().unwrap().to_owned();
    let held = listed(&paul, "relance-paiement").await["held"].clone();
    assert_eq!(
        held,
        json!({
            "skillId": id,
            "status": "draft",
            "fromCatalog": false,
            "catalogVersion": null,
            "preparedVersion": null,
            "changedActive": false,
        })
    );

    let refused = add(&paul, "conseil-services", "relance-paiement").await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert!(
        refused.text().contains("porte déjà ce nom"),
        "{}",
        refused.text()
    );
    let read = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(read["skill"]["latestVersion"], 1);
    assert_eq!(read["cases"], json!([]));
    remove(&paul, &id).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_what_the_catalogue_holds_is_added() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let count = |skills: Value| skills["skills"].as_array().unwrap().len();
    let before = count(paul.get(SKILLS).await.json());
    for (pack, skill) in [
        ("inconnu", "rapport-intervention"),
        // A skill of another pack than the one named.
        ("tous-metiers", "rapport-intervention"),
        ("btp-maintenance", "inconnue"),
    ] {
        let answer = add(&paul, pack, skill).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{pack} {skill}");
    }
    let stray = paul
        .post(
            ADDITIONS,
            json!({ "pack": "btp-maintenance", "skill": "rapport-intervention", "version": 2 }),
        )
        .await;
    assert_eq!(stray.status, StatusCode::BAD_REQUEST);
    assert_eq!(count(paul.get(SKILLS).await.json()), before);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_a_company_wide_skills_administrator_reaches_the_catalogue() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let mut team_admin = create_partial_admin(&api, &paul, "catalogue.partiel").await;
    let team_admin = activate(&api, &mut team_admin).await;
    let since = latest_entry(&api).await;
    for client in [&marc, &team_admin] {
        assert_eq!(client.get(CATALOG).await.status, StatusCode::FORBIDDEN);
        let answer = add(client, "tous-metiers", "synthese-document").await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{}", answer.text());
    }
    // Neither addition was written, and both were audited.
    assert_eq!(
        listed(&paul, "synthese-document").await["held"],
        Value::Null
    );
    assert_eq!(refusals_since(&api, since).await.len(), 2);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn another_company_s_skills_say_nothing_of_this_one() {
    let api = TestApi::start().await;
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    sqlx::query(
        "insert into skills (tenant_id, name, description, catalog_pack) \
         values ($1, 'compte-rendu-reunion', 'Celle d’une autre entreprise.', 'tous-metiers')",
    )
    .bind(OTHER_TENANT_ID)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let paul = api.sign_in(user::PAUL).await;
    assert_eq!(
        listed(&paul, "compte-rendu-reunion").await["held"],
        Value::Null
    );
    let added = add(&paul, "tous-metiers", "compte-rendu-reunion").await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    remove(&paul, added.json()["id"].as_str().unwrap()).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn no_more_skills_are_added_than_the_index_holds() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let active = paul.get(SKILLS).await.json()["skills"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["status"] == "active")
        .count() as i64;
    let mut made = Vec::new();
    for n in active..MAX_ACTIVE_SKILLS {
        let created = paul
            .post(
                SKILLS,
                json!({
                    "name": format!("procedure-{n}"),
                    "description": "Une procédure de l’entreprise.",
                    "content": "1. Étape.",
                }),
            )
            .await;
        let id = created.json()["id"].as_str().unwrap().to_owned();
        let on = paul
            .put(
                &format!("{SKILLS}/{id}/activation"),
                json!({ "version": 1 }),
            )
            .await;
        assert_eq!(on.status, StatusCode::OK, "{}", on.text());
        made.push(id);
    }
    let refused = add(&paul, "tous-metiers", "synthese-document").await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    assert!(
        refused
            .text()
            .contains(&format!("Au plus {MAX_ACTIVE_SKILLS}"))
    );
    assert_eq!(
        listed(&paul, "synthese-document").await["held"],
        Value::Null
    );
    for id in made {
        remove(&paul, &id).await;
    }
}
