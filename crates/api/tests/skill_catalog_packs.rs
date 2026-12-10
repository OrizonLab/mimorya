//! The operator's skill packs (ADR-234): a pack put in the folder
//! `MIMORYA_SKILL_PACKS_DIR` is offered after the platform's and added as
//! one of them is; a pack the platform refuses, or that would take a name
//! the catalogue already gives, stops the start, said in French.

use crate::support;

use std::fs;
use std::path::PathBuf;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::json;
use support::TestApi;

const CATALOG: &str = "/admin/skill-catalog";
const SKILLS: &str = "/admin/skills";

const MANIFEST: &str = r#"{
  "title": "Procédures maison",
  "description": "Les procédures propres à l’entreprise de l’exploitant.",
  "skills": [
    {
      "name": "accueil-nouvel-arrivant",
      "description": "Préparer l’arrivée d’un nouveau collaborateur.",
      "version": 2,
      "suggestion": "Prépare l’arrivée de notre nouvelle technicienne lundi.",
      "qualityCriteria": ["Liste le matériel à préparer."],
      "cases": [
        {
          "name": "Arrivée d’une technicienne",
          "request": "Prépare l’arrivée de notre nouvelle technicienne lundi.",
          "criteria": ["Liste le matériel à préparer."]
        }
      ]
    }
  ]
}"#;

const CONTENT: &str = "# Accueil d’un nouvel arrivant\n\n1. Préparer son matériel.";

/// A packs folder of this test alone, holding the pack `key` written from
/// `manifest`.
fn packs_folder(test: &str, key: &str, manifest: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mimorya-packs-it-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join(key)).unwrap();
    fs::write(path.join(key).join("pack.json"), manifest).unwrap();
    fs::write(path.join(key).join("accueil-nouvel-arrivant.md"), CONTENT).unwrap();
    path
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_operator_s_pack_is_offered_after_the_platform_s_and_added() {
    let folder = packs_folder("offered", "procedures-maison", MANIFEST);
    let api = TestApi::start_with(&[("MIMORYA_SKILL_PACKS_DIR", folder.to_str().unwrap())]).await;
    let paul = api.sign_in(user::PAUL).await;
    let catalog = paul.get(CATALOG).await.json();
    let packs = catalog["packs"].as_array().unwrap();
    let keys: Vec<&str> = packs.iter().map(|p| p["key"].as_str().unwrap()).collect();
    assert_eq!(
        keys,
        [
            "tous-metiers",
            "btp-maintenance",
            "conseil-services",
            "procedures-maison"
        ]
    );
    let skill = &packs[3]["skills"][0];
    assert_eq!(skill["name"], "accueil-nouvel-arrivant");
    assert_eq!(skill["version"], 2);
    assert_eq!(skill["cases"], 1);

    let added = paul
        .post(
            "/admin/skill-catalog/additions",
            json!({ "pack": "procedures-maison", "skill": "accueil-nouvel-arrivant" }),
        )
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    let id = added.json()["id"].as_str().unwrap().to_owned();
    let read = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(read["skill"]["status"], "active");
    let version = &read["versions"][0];
    assert_eq!(version["content"], CONTENT);
    assert_eq!(
        version["changelog"],
        "Version 2 du catalogue « Procédures maison »"
    );
    assert_eq!(read["cases"].as_array().unwrap().len(), 1);

    paul.delete(&format!("{SKILLS}/{id}/activation")).await;
    let deleted = paul.delete(&format!("{SKILLS}/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    let _ = fs::remove_dir_all(folder);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_pack_that_breaks_the_catalogue_stops_the_start() {
    // A skill's name the platform's pack « BTP et maintenance » gives.
    let taken = MANIFEST.replace("accueil-nouvel-arrivant", "rapport-intervention");
    let folder = packs_folder("taken", "procedures-maison", &taken);
    fs::rename(
        folder.join("procedures-maison/accueil-nouvel-arrivant.md"),
        folder.join("procedures-maison/rapport-intervention.md"),
    )
    .unwrap();
    let refused =
        TestApi::refused_start(&[("MIMORYA_SKILL_PACKS_DIR", folder.to_str().unwrap())]).await;
    assert!(
        refused.contains(
            "MIMORYA_SKILL_PACKS_DIR : Paquet « procedures-maison » : la compétence \
             « rapport-intervention » est déjà celle du paquet « btp-maintenance »"
        ),
        "{refused}"
    );
    let _ = fs::remove_dir_all(folder);

    // A pack the platform refuses: one evaluation criterion missing.
    let unjudged = MANIFEST.replace(
        "\"criteria\": [\"Liste le matériel à préparer.\"]",
        "\"criteria\": []",
    );
    assert_ne!(unjudged, MANIFEST);
    let folder = packs_folder("unjudged", "procedures-maison", &unjudged);
    let refused =
        TestApi::refused_start(&[("MIMORYA_SKILL_PACKS_DIR", folder.to_str().unwrap())]).await;
    assert!(
        refused.starts_with("MIMORYA_SKILL_PACKS_DIR : Paquet « procedures-maison »"),
        "{refused}"
    );
    let _ = fs::remove_dir_all(folder);

    // A folder the API cannot read.
    let refused =
        TestApi::refused_start(&[("MIMORYA_SKILL_PACKS_DIR", "/nonexistent/mimorya-packs")]).await;
    assert!(
        refused.starts_with("MIMORYA_SKILL_PACKS_DIR : dossier /nonexistent/mimorya-packs"),
        "{refused}"
    );
}
