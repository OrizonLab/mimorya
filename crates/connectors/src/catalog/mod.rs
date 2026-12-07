//! The catalogue of connectors (ADR-248): popular applications whose
//! publisher runs an MCP server of its own, that a company adds in one click
//! instead of typing an address and declaring its OAuth by hand. Each entry
//! says where the server is, what the assistant reaches there and how a
//! company authorizes it (`entry.rs`); the platform's are built in
//! (`builtin.rs`), the whole catalogue checked once (`whole.rs`). Pure:
//! adding one is the administration's (`api`), connecting to it the MCP
//! connector's.

mod builtin;
mod entry;
mod whole;

pub use builtin::builtin_connectors;
pub use entry::{
    CatalogAuthorization, CatalogCategory, CatalogConnector, MAX_DOCUMENTATION_CHARS,
    MAX_NAME_CHARS, MAX_NOTE_CHARS, MAX_PUBLISHER_CHARS, MAX_STEPS_CHARS, MAX_SUMMARY_CHARS,
    entry_problem,
};
pub use whole::ConnectorCatalog;

#[cfg(test)]
mod tests;
