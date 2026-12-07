//! Applications of the catalogue of connectors that the tests serve
//! themselves (ADR-248), given to the app after the platform's, and how an
//! administrator reads and adds them.

use mimorya_connectors::catalog::{CatalogAuthorization, CatalogCategory, CatalogConnector};
use mimorya_connectors::mcp::oauth::OAuthHolder;
use serde_json::{Value, json};

use super::{Client, TestApi, TestResponse};

/// The catalogue as the administration reads it.
pub const CATALOG: &str = "/admin/connector-catalog";
const ADDITIONS: &str = "/admin/connector-catalog/additions";

/// The application `key` at `url`, its tools named by `prefix`.
pub fn application(
    key: &str,
    prefix: &str,
    url: &str,
    authorization: CatalogAuthorization,
) -> CatalogConnector {
    CatalogConnector {
        key: key.into(),
        name: format!("Application {prefix}"),
        publisher: "Éditeur des tests".into(),
        category: CatalogCategory::Files,
        summary: "Des fichiers simulés pour les tests.".into(),
        url: url.into(),
        prefix: prefix.into(),
        authorization,
        note: Some("Rôle d’administrateur requis chez l’éditeur.".into()),
        documentation: "https://docs.example.com/mcp".into(),
    }
}

/// OAuth, the platform registering its own client, for each person.
pub fn registered() -> CatalogAuthorization {
    CatalogAuthorization::Registered {
        holder: OAuthHolder::Person,
    }
}

/// OAuth, with a client the administrator creates, for each person.
pub fn client() -> CatalogAuthorization {
    CatalogAuthorization::Client {
        holder: OAuthHolder::Person,
        steps: "Créez un client chez l’éditeur.".into(),
    }
}

/// A token the administrator creates.
pub fn token() -> CatalogAuthorization {
    CatalogAuthorization::Token {
        steps: "Créez un jeton chez l’éditeur.".into(),
    }
}

/// The app, with `applications` in its catalogue, on a private network.
pub async fn start(applications: Vec<CatalogConnector>) -> TestApi {
    TestApi::start_with_catalog(&super::mcp::PRIVATE_DEPLOYMENT, applications).await
}

/// The application `key`, as the administration reads it.
pub async fn shown(admin: &Client<'_>, key: &str) -> Value {
    let read = admin.get(CATALOG).await;
    assert_eq!(read.status, axum::http::StatusCode::OK, "{}", read.text());
    read.json()["applications"]
        .as_array()
        .expect("applications")
        .iter()
        .find(|application| application["key"] == key)
        .cloned()
        .unwrap_or_else(|| panic!("{key} is in the catalogue"))
}

/// Adds the application `key` with what `typed` holds.
pub async fn try_add(admin: &Client<'_>, key: &str, typed: Value) -> TestResponse {
    let mut body = json!({ "key": key });
    if let (Some(body), Some(typed)) = (body.as_object_mut(), typed.as_object()) {
        body.extend(typed.clone());
    }
    admin.post(ADDITIONS, body).await
}

/// Same, which must be accepted: what it answers.
pub async fn add(admin: &Client<'_>, key: &str, typed: Value) -> Value {
    let added = try_add(admin, key, typed).await;
    assert_eq!(
        added.status,
        axum::http::StatusCode::CREATED,
        "{}",
        added.text()
    );
    added.json()
}

/// How many connectors the company has.
pub async fn connectors(admin: &Client<'_>) -> usize {
    admin.get("/admin/connectors").await.json()["instances"]
        .as_array()
        .expect("instances")
        .len()
}
