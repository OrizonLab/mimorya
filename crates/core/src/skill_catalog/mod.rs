//! The platform's catalogue of skills (ADR-233): packs of skills written for
//! a trade, that a company adds in one click instead of writing them. A pack
//! is a folder: its `pack.json` and one Markdown file per skill (`pack.rs`).
//! The platform's own packs are built in (`builtin.rs`); its operator may
//! add others, read from a folder by the API (ADR-234), the catalogue
//! keeping them whole (`catalog.rs`). Every part of a pack passes the rules
//! of an administrator's own skill. Pure functions.

mod builtin;
mod catalog;
mod pack;

pub use builtin::builtin_packs;
pub use catalog::{MAX_OPERATOR_PACKS, SkillCatalog, WELCOME_SUGGESTIONS};
pub use pack::{
    CatalogPack, CatalogSkill, MANIFEST, MAX_PACK_DESCRIPTION_CHARS, MAX_SKILLS_PER_PACK,
    MAX_SUGGESTION_CHARS, MAX_TITLE_CHARS, read_pack,
};

#[cfg(test)]
mod tests;
