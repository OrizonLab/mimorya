//! The catalogue of connectors (`connector:manage`, company-wide, ADR-248):
//! its applications, each with whether the company added it already, and
//! the body that adds one. A token or a client's secret typed with it is
//! never returned.

use mimorya_connectors::catalog::{CatalogAuthorization, CatalogCategory, CatalogConnector};
use mimorya_connectors::mcp::oauth::OAuthHolder;
use mimorya_db::repositories::catalog_connectors::CatalogConnectorRow;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use super::McpOAuth;
use crate::http::{trimmed, trimmed_opt};

/// `GET /admin/connector-catalog`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorCatalog {
    pub applications: Vec<CatalogApplication>,
    /// The platform's return address, which a client created at a
    /// publisher must accept.
    pub oauth_redirect_uri: String,
    /// Whether the server can seal a token or a secret
    /// (`MIMORYA_MASTER_KEY`): without it, only an application whose
    /// client, created at the publisher, is public can be added.
    pub secrets_available: bool,
}

/// What the application is used for, as the catalogue groups them.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CatalogApplicationCategory {
    ProjectManagement,
    Knowledge,
    CustomerRelations,
    Payments,
    Commerce,
    Files,
    Development,
    Automation,
}

impl From<CatalogCategory> for CatalogApplicationCategory {
    fn from(category: CatalogCategory) -> Self {
        match category {
            CatalogCategory::ProjectManagement => Self::ProjectManagement,
            CatalogCategory::Knowledge => Self::Knowledge,
            CatalogCategory::CustomerRelations => Self::CustomerRelations,
            CatalogCategory::Payments => Self::Payments,
            CatalogCategory::Commerce => Self::Commerce,
            CatalogCategory::Files => Self::Files,
            CatalogCategory::Development => Self::Development,
            CatalogCategory::Automation => Self::Automation,
        }
    }
}

/// How a company authorizes an application's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CatalogApplicationAuthorization {
    /// OAuth, the platform registering its own client: nothing to type.
    Registered,
    /// OAuth, with a client the administrator creates at the publisher.
    Client,
    /// A token the administrator creates at the publisher.
    Token,
}

/// An application of the catalogue.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogApplication {
    pub key: String,
    pub name: String,
    pub publisher: String,
    pub category: CatalogApplicationCategory,
    pub category_label: String,
    pub summary: String,
    /// The publisher's MCP server.
    pub url: String,
    pub authorization: CatalogApplicationAuthorization,
    /// Whether each person authorizes it with their own account, rather
    /// than the company once.
    pub per_person: bool,
    /// What the administrator does at the publisher first, if anything.
    pub steps: Option<String>,
    /// What the company must have or allow at the publisher first, if
    /// anything.
    pub note: Option<String>,
    /// The publisher's page about its server.
    pub documentation: String,
    /// The company's connector added from it, if it was.
    pub added: Option<Uuid>,
}

impl CatalogApplication {
    /// `application`, with the company's connector of it among `added`.
    pub fn of(application: &CatalogConnector, added: &[CatalogConnectorRow]) -> Self {
        let authorization = match application.authorization {
            CatalogAuthorization::Registered { .. } => CatalogApplicationAuthorization::Registered,
            CatalogAuthorization::Client { .. } => CatalogApplicationAuthorization::Client,
            CatalogAuthorization::Token { .. } => CatalogApplicationAuthorization::Token,
        };
        Self {
            key: application.key.clone(),
            name: application.name.clone(),
            publisher: application.publisher.clone(),
            category: application.category.into(),
            category_label: application.category.label().to_string(),
            summary: application.summary.clone(),
            url: application.url.clone(),
            authorization,
            per_person: application.authorization.holder() == OAuthHolder::Person,
            steps: application.authorization.steps().map(str::to_string),
            note: application.note.clone(),
            documentation: application.documentation.clone(),
            added: added
                .iter()
                .find(|row| row.catalog_key == application.key)
                .map(|row| row.id),
        }
    }
}

/// Body of `POST /admin/connector-catalog/additions`: the application
/// `key` added, with what its authorization asks the administrator to type.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogConnectorAddition {
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 2, max = 40))]
    pub key: String,
    /// For an application authorized by a token.
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[ts(optional)]
    pub token: Option<String>,
    /// For an application authorized with a client created at the
    /// publisher.
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[ts(optional)]
    pub client_id: Option<String>,
    /// Absent or blank: a public client.
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[ts(optional)]
    pub client_secret: Option<String>,
}

/// What `POST /admin/connector-catalog/additions` answers.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogConnectorAdded {
    /// The connector added.
    pub id: Uuid,
    /// Its OAuth as declared, ready to authorize.
    pub oauth: Option<McpOAuth>,
    /// Why the publisher's server refused the declaration, the connector
    /// kept: it is declared again from its card.
    pub problem: Option<String>,
}
