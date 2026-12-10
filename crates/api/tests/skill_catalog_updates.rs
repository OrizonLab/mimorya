//! A newer version of the catalogue offered to a company that added the
//! skill (ADR-235): the operator's pack moves to version 2 and the API
//! restarts; the catalogue says so, and a company-wide administrator of the
//! skills prepares it as a draft version, the version active untouched, the
//! cases the company lacks added and its own never changed, audited
//! without the content. A version already taken, a skill the company wrote
//! itself, added from another pack or does not hold, another company's skill
//! and anyone else than a company-wide administrator of the skills are
//! refused.

use crate::support;

use std::fs;
use std::path::PathBuf;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, user};
use mimorya_db::testing::OTHER_TENANT_ID;
use serde_json::{Value, json};
use support::accounts::{activate, create_partial_admin};
use support::refusals::{entries_since, latest_entry, refusals_since};
use support::{Client, TestApi, TestResponse};

const CATALOG: &str = "/admin/skill-catalog";
const UPDATES: &str = "/admin/skill-catalog/updates";
const SKILLS: &str = "/admin/skills";
const PACK: &str = "procedures-maison";
const NAME: &str = "accueil-nouvel-arrivant";
const FIRST: &str = "# Accueil d’un nouvel arrivant\n\n1. Préparer son matériel.";
const SECOND: &str = "# Accueil d’un nouvel arrivant\n\n1. Préparer son matériel.\n2. Prévoir \
                      son parrain.";

/// The pack's manifest at `version`: the second adds a criterion and a case.
fn manifest(version: i32) -> String {
    let (criteria, cases) = if version == 1 {
        (r#"["Liste le matériel à préparer."]"#, CASE.to_owned())
    } else {
        (
            r#"["Liste le matériel à préparer.", "Nomme un parrain."]"#,
            format!("{CASE}, {NEW_CASE}"),
        )
    };
    format!(
        r#"{{
  "title": "Procédures maison",
  "description": "Les procédures propres à l’entreprise de l’exploitant.",
  "skills": [
    {{
      "name": "{NAME}",
      "description": "Préparer l’arrivée d’un nouveau collaborateur.",
      "version": {version},
      "suggestion": "Prépare l’arrivée de notre nouvelle technicienne lundi.",
      "qualityCriteria": {criteria},
      "cases": [{cases}]
    }}
  ]
}}"#
    )
}

const CASE: &str = r#"{ "name": "Arrivée d’une technicienne",
  "request": "Prépare l’arrivée de notre nouvelle technicienne lundi.",
  "criteria": ["Liste le matériel à préparer."] }"#;
const NEW_CASE: &str = r#"{ "name": "Arrivée sans date",
  "request": "Prépare l’arrivée d’un nouveau technicien.",
  "criteria": ["Demande la date d’arrivée."] }"#;

/// The API with the pack at `version` in its folder, as after a restart.
async fn started(test: &str, version: i32) -> (TestApi, PathBuf) {
    let path = std::env::temp_dir().join(format!(
        "mimorya-updates-{}-{test}-{version}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join(PACK)).unwrap();
    fs::write(path.join(PACK).join("pack.json"), manifest(version)).unwrap();
    let content = if version == 1 { FIRST } else { SECOND };
    fs::write(path.join(PACK).join(format!("{NAME}.md")), content).unwrap();
    let api = TestApi::start_with(&[("MIMORYA_SKILL_PACKS_DIR", path.to_str().unwrap())]).await;
    (api, path)
}

/// The skill added by Paul from the pack at version 1; its id.
async fn added_at_first_version(test: &str) -> String {
    let (api, folder) = started(test, 1).await;
    let paul = api.sign_in(user::PAUL).await;
    let added = paul
        .post(
            "/admin/skill-catalog/additions",
            json!({ "pack": PACK, "skill": NAME }),
        )
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    let _ = fs::remove_dir_all(folder);
    added.json()["id"].as_str().unwrap().to_owned()
}

async fn prepare(client: &Client<'_>, pack: &str, skill: &str) -> TestResponse {
    client
        .post(UPDATES, json!({ "pack": pack, "skill": skill }))
        .await
}

/// What the company holds of the pack's skill, as `client` reads it.
async fn held(client: &Client<'_>) -> Value {
    let catalog = client.get(CATALOG).await;
    assert_eq!(catalog.status, StatusCode::OK, "{}", catalog.text());
    let packs = catalog.json()["packs"].as_array().unwrap().clone();
    let pack = packs.iter().find(|p| p["key"] == PACK).expect("the pack");
    pack["skills"][0]["held"].clone()
}

/// Retires then deletes the company's skill `id`.
async fn remove(paul: &Client<'_>, id: &str) {
    paul.delete(&format!("{SKILLS}/{id}/activation")).await;
    let deleted = paul.delete(&format!("{SKILLS}/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_catalogue_s_newer_version_is_prepared_as_a_draft() {
    let id = added_at_first_version("draft").await;
    let (api, folder) = started("draft", 2).await;
    let paul = api.sign_in(user::PAUL).await;
    assert_eq!(
        held(&paul).await,
        json!({
            "skillId": id,
            "status": "active",
            "fromCatalog": true,
            "catalogVersion": 1,
            "preparedVersion": null,
            "changedActive": false,
        })
    );
    let since = latest_entry(&api).await;

    let prepared = prepare(&paul, PACK, NAME).await;
    assert_eq!(prepared.status, StatusCode::CREATED, "{}", prepared.text());
    assert_eq!(prepared.json()["version"], 2);
    let read = paul.get(&format!("{SKILLS}/{id}")).await.json();
    // The version active is the first one still: the second is a draft.
    assert_eq!(read["skill"]["activeVersion"], 1);
    let draft = &read["versions"][0];
    assert_eq!(draft["version"], 2);
    assert_eq!(draft["status"], "draft");
    assert_eq!(draft["content"], SECOND);
    assert_eq!(
        draft["changelog"],
        "Version 2 du catalogue « Procédures maison »"
    );
    assert_eq!(
        draft["qualityCriteria"],
        json!(["Liste le matériel à préparer.", "Nomme un parrain."])
    );
    assert_eq!(read["versions"][1]["content"], FIRST);
    // The case the company lacked is added, its own kept.
    let cases: Vec<&str> = read["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(cases, ["Arrivée d’une technicienne", "Arrivée sans date"]);
    assert_eq!(held(&paul).await["preparedVersion"], 2);
    assert_eq!(held(&paul).await["catalogVersion"], 2);
    // Audited once, what was prepared and not what it says.
    let audit = entries_since(&api, since).await;
    assert_eq!(
        audit.matches("skill.catalog_version_prepared").count(),
        1,
        "{audit}"
    );
    assert!(audit.contains("\"casesAdded\":1"), "{audit}");
    assert!(!audit.contains("parrain"), "{audit}");

    // Prepared once: the second time, the catalogue's version is there.
    let again = prepare(&paul, PACK, NAME).await;
    assert_eq!(again.status, StatusCode::CONFLICT, "{}", again.text());
    assert!(
        again
            .text()
            .contains("La version 2 du catalogue est déjà dans cette compétence"),
        "{}",
        again.text()
    );
    // Activated as any version, the skill is the catalogue's again.
    let on = paul
        .put(
            &format!("{SKILLS}/{id}/activation"),
            json!({ "version": 2 }),
        )
        .await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.text());
    let now = held(&paul).await;
    assert_eq!(
        (&now["catalogVersion"], &now["preparedVersion"]),
        (&json!(2), &Value::Null)
    );

    remove(&paul, &id).await;
    let _ = fs::remove_dir_all(folder);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_company_s_own_version_is_said_and_stays_active() {
    let id = added_at_first_version("own").await;
    let (api, folder) = started("own", 2).await;
    let paul = api.sign_in(user::PAUL).await;
    let own = paul
        .post(
            &format!("{SKILLS}/{id}/versions"),
            json!({ "content": "# Notre accueil\n\n1. Notre façon.", "changelog": "La nôtre" }),
        )
        .await;
    assert_eq!(own.status, StatusCode::CREATED, "{}", own.text());
    let on = paul
        .put(
            &format!("{SKILLS}/{id}/activation"),
            json!({ "version": 2 }),
        )
        .await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.text());
    // Its cases fill the skill's limit: the catalogue's new one waits.
    for n in 1..10 {
        let case = json!({ "name": format!("Cas {n}"), "request": "Une demande.", "criteria": ["Y répond."] });
        let written = paul.post(&format!("{SKILLS}/{id}/cases"), case).await;
        assert_eq!(written.status, StatusCode::CREATED, "{}", written.text());
    }
    let held_now = held(&paul).await;
    assert_eq!(held_now["changedActive"], true);
    assert_eq!(held_now["catalogVersion"], 1);
    let since = latest_entry(&api).await;

    let prepared = prepare(&paul, PACK, NAME).await;
    assert_eq!(prepared.status, StatusCode::CREATED, "{}", prepared.text());
    assert_eq!(prepared.json()["version"], 3);
    let read = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(read["skill"]["activeVersion"], 2);
    assert_eq!(read["cases"].as_array().unwrap().len(), 10);
    let audit = entries_since(&api, since).await;
    assert!(audit.contains("\"casesLeft\":1"), "{audit}");
    assert_eq!(held(&paul).await["preparedVersion"], 3);

    remove(&paul, &id).await;
    let _ = fs::remove_dir_all(folder);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_a_skill_added_from_the_catalogue_is_prepared() {
    let (api, folder) = started("refused", 2).await;
    let paul = api.sign_in(user::PAUL).await;
    let absent = prepare(&paul, PACK, NAME).await;
    assert_eq!(absent.status, StatusCode::NOT_FOUND, "{}", absent.text());
    let unknown = prepare(&paul, PACK, "rapport-intervention").await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND, "{}", unknown.text());
    let stray = paul
        .post(
            UPDATES,
            json!({ "pack": PACK, "skill": NAME, "version": 2 }),
        )
        .await;
    assert_eq!(stray.status, StatusCode::BAD_REQUEST);

    // A skill of that name the company wrote itself is never replaced.
    let own = paul
        .post(
            SKILLS,
            json!({
                "name": NAME,
                "description": "Notre accueil à nous.",
                "content": "# Notre accueil\n\n1. Notre façon.",
            }),
        )
        .await;
    assert_eq!(own.status, StatusCode::CREATED, "{}", own.text());
    let written = prepare(&paul, PACK, NAME).await;
    assert_eq!(written.status, StatusCode::CONFLICT, "{}", written.text());
    assert!(written.text().contains("écrite par votre entreprise"));
    // Added from another pack, since withdrawn: said so, never replaced.
    let id = own.json()["id"].as_str().unwrap().to_owned();
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    sqlx::query("update skills set catalog_pack = 'ancien-paquet' where id = $1::uuid")
        .bind(&id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let elsewhere = prepare(&paul, PACK, NAME).await;
    assert_eq!(
        elsewhere.status,
        StatusCode::CONFLICT,
        "{}",
        elsewhere.text()
    );
    assert!(
        elsewhere
            .text()
            .contains("ajoutée d’un autre paquet du catalogue"),
        "{}",
        elsewhere.text()
    );
    remove(&paul, &id).await;
    let _ = fs::remove_dir_all(folder);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_a_company_wide_skills_administrator_prepares_a_version() {
    let id = added_at_first_version("access").await;
    let (api, folder) = started("access", 2).await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let mut team_admin = create_partial_admin(&api, &paul, "mise-a-jour.partiel").await;
    let team_admin = activate(&api, &mut team_admin).await;
    let since = latest_entry(&api).await;
    for client in [&marc, &team_admin] {
        let answer = prepare(client, PACK, NAME).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{}", answer.text());
    }
    // Neither preparation was written, and both were audited.
    assert_eq!(held(&paul).await["catalogVersion"], 1);
    assert_eq!(refusals_since(&api, since).await.len(), 2);
    remove(&paul, &id).await;
    let _ = fs::remove_dir_all(folder);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn another_company_s_skill_is_never_prepared() {
    let (api, folder) = started("other", 2).await;
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    let other: uuid::Uuid = sqlx::query_scalar(
        "insert into skills (tenant_id, name, description, catalog_pack) \
         values ($1, $2, 'Celle d’une autre entreprise.', $3) returning id",
    )
    .bind(OTHER_TENANT_ID)
    .bind(NAME)
    .bind(PACK)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    sqlx::query(
        "insert into skill_versions (tenant_id, skill_id, version, content, changelog, \
         catalog_version) values ($1, $2, 1, 'Leur procédure.', '', 1)",
    )
    .bind(OTHER_TENANT_ID)
    .bind(other)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let paul = api.sign_in(user::PAUL).await;
    assert_eq!(held(&paul).await, Value::Null);
    let answer = prepare(&paul, PACK, NAME).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND, "{}", answer.text());
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    let versions: i64 =
        sqlx::query_scalar("select count(*) from skill_versions where skill_id = $1")
            .bind(other)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    sqlx::query("delete from skills where id = $1")
        .bind(other)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(versions, 1);
    let _ = fs::remove_dir_all(folder);
}
