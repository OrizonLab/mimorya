//! The applications the platform ships in its catalogue (ADR-248), read
//! from `connectors.json`, built into it. A file that cannot be read stops
//! the catalogue from being made, as a refused entry does; the tests read
//! it, so that it always can.

use super::entry::CatalogConnector;

/// The file, as built into the platform.
pub(super) const FILE: &str = include_str!("connectors.json");

/// The platform's applications, in the order the catalogue shows them; why
/// the file cannot be read, if it cannot.
pub fn builtin_connectors() -> Result<Vec<CatalogConnector>, String> {
    serde_json::from_str(FILE)
        .map_err(|error| format!("Catalogue des applications illisible : {error}"))
}
