//! The applications the platform ships in its catalogue (ADR-248), read once
//! from `connectors.json`, built into it. A file that cannot be read leaves
//! none; the tests read it, so that it always can.

use std::sync::LazyLock;

use super::entry::CatalogConnector;

/// The file, as built into the platform.
pub(super) const FILE: &str = include_str!("connectors.json");

static BUILTIN: LazyLock<Vec<CatalogConnector>> =
    LazyLock::new(|| serde_json::from_str(FILE).unwrap_or_default());

/// The platform's applications, in the order the catalogue shows them.
pub fn builtin_connectors() -> &'static [CatalogConnector] {
    &BUILTIN
}
