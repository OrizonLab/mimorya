//! The whole catalogue of connectors (ADR-248): the platform's applications
//! (`builtin.rs`), then those given after them — the operator's (ADR-249),
//! those a test adds for its simulated servers. Each passes the rules of an
//! entry, and no two share a key or a prefix: the catalogue is refused whole
//! otherwise.

use std::collections::HashSet;

use super::builtin::builtin_connectors;
use super::entry::{CatalogConnector, entry_problem};
use crate::outbound::NetworkPolicy;

/// The applications a company can add from the catalogue, in its order.
#[derive(Debug, Clone, Default)]
pub struct ConnectorCatalog {
    entries: Vec<CatalogConnector>,
}

impl ConnectorCatalog {
    /// The platform's applications then `added`, their addresses read under
    /// `network`; why they cannot make a catalogue, if they cannot.
    pub fn new(added: Vec<CatalogConnector>, network: NetworkPolicy) -> Result<Self, String> {
        let entries: Vec<CatalogConnector> =
            builtin_connectors()?.into_iter().chain(added).collect();
        let mut keys = HashSet::new();
        let mut prefixes = HashSet::new();
        for entry in &entries {
            if let Some(problem) = entry_problem(entry, network) {
                return Err(problem);
            }
            if !keys.insert(entry.key.as_str()) {
                return Err(format!(
                    "« {} » : clé déjà prise dans le catalogue",
                    entry.key
                ));
            }
            if !prefixes.insert(entry.prefix.as_str()) {
                return Err(format!(
                    "« {} » : préfixe « {} » déjà pris dans le catalogue",
                    entry.key, entry.prefix
                ));
            }
        }
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[CatalogConnector] {
        &self.entries
    }

    /// The application of this key, if the catalogue has it.
    pub fn find(&self, key: &str) -> Option<&CatalogConnector> {
        self.entries.iter().find(|entry| entry.key == key)
    }
}
