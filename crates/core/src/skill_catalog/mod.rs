//! The platform's catalogue of skills (ADR-233): packs of skills written for
//! a trade, that a company adds in one click instead of writing them. A pack
//! is a folder: its `pack.json` and one Markdown file per skill (`pack.rs`).
//! The platform's own packs are built in (`builtin.rs`); every part of them
//! passes the rules of an administrator's own skill. Pure functions.

mod builtin;
mod pack;

pub use builtin::{builtin_packs, find_skill};
pub use pack::{
    CatalogPack, CatalogSkill, MANIFEST, MAX_DESCRIPTION_CHARS, MAX_SKILLS_PER_PACK,
    MAX_SUGGESTION_CHARS, MAX_TITLE_CHARS, read_pack,
};

#[cfg(test)]
mod tests;
