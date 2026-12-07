//! An application of the catalogue of connectors (ADR-248): the publisher's
//! own MCP server, reached over HTTPS, and how a company authorizes it —
//! the platform registering its own OAuth client there, a client the
//! administrator creates at the publisher, or a token. Every text is French,
//! bounded, and the addresses pass the rules of an address an administrator
//! types (`outbound`).

use serde::{Deserialize, Serialize};

use crate::mcp::oauth::OAuthHolder;
use crate::outbound::{NetworkPolicy, prefix_problem, url_problem};

pub const MAX_NAME_CHARS: usize = 40;
pub const MAX_PUBLISHER_CHARS: usize = 60;
pub const MAX_SUMMARY_CHARS: usize = 160;
pub const MAX_STEPS_CHARS: usize = 600;
pub const MAX_NOTE_CHARS: usize = 300;
pub const MAX_DOCUMENTATION_CHARS: usize = 300;

/// What the application is used for, as the catalogue groups them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogCategory {
    ProjectManagement,
    Knowledge,
    CustomerRelations,
    Payments,
    Commerce,
    Files,
    Development,
    Automation,
}

impl CatalogCategory {
    /// The category as the catalogue names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::ProjectManagement => "Gestion de projet",
            Self::Knowledge => "Documentation et connaissances",
            Self::CustomerRelations => "Relation client",
            Self::Payments => "Paiement et finance",
            Self::Commerce => "Commerce en ligne",
            Self::Files => "Fichiers",
            Self::Development => "Développement",
            Self::Automation => "Automatisation",
        }
    }
}

/// How a company authorizes the application's server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CatalogAuthorization {
    /// OAuth, the platform registering its own client at the publisher's
    /// authorization server (RFC 7591, ADR-173).
    Registered { holder: OAuthHolder },
    /// OAuth, with a client the administrator creates at the publisher,
    /// following `steps`.
    Client { holder: OAuthHolder, steps: String },
    /// A token the administrator creates at the publisher, following
    /// `steps`: the company's, for every run.
    Token { steps: String },
}

impl CatalogAuthorization {
    /// Who authorizes the server: a token is always the company's.
    pub fn holder(&self) -> OAuthHolder {
        match self {
            Self::Registered { holder } | Self::Client { holder, .. } => *holder,
            Self::Token { .. } => OAuthHolder::Company,
        }
    }

    /// What the administrator does at the publisher, if anything.
    pub fn steps(&self) -> Option<&str> {
        match self {
            Self::Registered { .. } => None,
            Self::Client { steps, .. } | Self::Token { steps } => Some(steps),
        }
    }
}

/// An application of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogConnector {
    /// Names it in the catalogue and on the connectors added from it.
    pub key: String,
    /// The application's name, the connector's once added.
    pub name: String,
    /// Who publishes the application and runs its server.
    pub publisher: String,
    pub category: CatalogCategory,
    /// What the assistant reaches there, in one sentence.
    pub summary: String,
    /// The publisher's MCP server, over HTTPS.
    pub url: String,
    /// The prefix naming its tools (`mcp_<prefix>_…`).
    pub prefix: String,
    pub authorization: CatalogAuthorization,
    /// What the company must have or allow at the publisher first, if
    /// anything: a plan, a role, an approval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The publisher's page about its server.
    pub documentation: String,
}

/// Why `entry` cannot be in the catalogue (in French), if it cannot, the
/// addresses read under `network`.
pub fn entry_problem(entry: &CatalogConnector, network: NetworkPolicy) -> Option<String> {
    let key = &entry.key;
    let well_formed = key.len() >= 2
        && key.len() <= 40
        && key.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
    if !well_formed {
        return Some(format!(
            "« {key} » : la clé, de 2 à 40 caractères, s’écrit en minuscules et chiffres, \
             séparés par des tirets"
        ));
    }
    let texts = [
        ("le nom", &entry.name, MAX_NAME_CHARS),
        ("l’éditeur", &entry.publisher, MAX_PUBLISHER_CHARS),
        ("le résumé", &entry.summary, MAX_SUMMARY_CHARS),
    ];
    let steps = entry
        .authorization
        .steps()
        .map(|steps| ("la marche à suivre", steps, MAX_STEPS_CHARS));
    let note = entry
        .note
        .as_deref()
        .map(|note| ("la note", note, MAX_NOTE_CHARS));
    for (what, text, most) in texts
        .iter()
        .map(|(w, t, m)| (*w, t.as_str(), *m))
        .chain(steps)
        .chain(note)
    {
        if text.trim().is_empty() || text.trim() != text {
            return Some(format!(
                "« {key} » : {what} est vide ou commence par un blanc"
            ));
        }
        if text.chars().count() > most {
            return Some(format!("« {key} » : {what} dépasse {most} caractères"));
        }
        if text.chars().any(char::is_control) {
            return Some(format!(
                "« {key} » : {what} contient un caractère de contrôle"
            ));
        }
    }
    if let Some(problem) = prefix_problem(&entry.prefix) {
        return Some(format!("« {key} » : {problem}"));
    }
    if let Some(problem) = url_problem(&entry.url, network) {
        return Some(format!("« {key} », adresse du serveur : {problem}"));
    }
    if !documentation_well_formed(&entry.documentation) {
        return Some(format!(
            "« {key} » : la documentation est une adresse https:// d’un nom de domaine"
        ));
    }
    None
}

/// Whether `page` is a public page of a domain over HTTPS, without
/// credentials; an anchor is allowed.
fn documentation_well_formed(page: &str) -> bool {
    page.len() <= MAX_DOCUMENTATION_CHARS
        && url::Url::parse(page).is_ok_and(|parsed| {
            parsed.scheme() == "https"
                && matches!(parsed.host(), Some(url::Host::Domain(_)))
                && parsed.username().is_empty()
                && parsed.password().is_none()
        })
}
