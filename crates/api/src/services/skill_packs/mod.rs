//! The skill catalogue the API offers (ADR-233, ADR-234): the platform's
//! packs, then those its operator puts in the folder `MIMORYA_SKILL_PACKS_DIR`,
//! read once when the API starts. A pack the platform refuses, a folder it
//! cannot read, or a pack that would break the catalogue stops the start,
//! said in French, as a brand refused does (ADR-222).

mod folder;

use std::path::Path;

use mimorya_core::skill_catalog::SkillCatalog;

pub use folder::{KEY, MAX_FILE_BYTES, read_folder};

/// The catalogue of a process: the operator's packs read when it serves
/// the API, which alone offers them.
pub fn load_catalog(folder: Option<&Path>, serves_http: bool) -> anyhow::Result<SkillCatalog> {
    let operator = match (folder, serves_http) {
        (Some(folder), true) => read_folder(folder)?,
        _ => Vec::new(),
    };
    SkillCatalog::with_operator_packs(operator)
        .map_err(|problem| anyhow::anyhow!("{KEY} : {problem}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_that_serves_no_http_reads_no_folder() {
        let unreadable = Path::new("/nonexistent/mimorya-skill-packs");
        let worker = load_catalog(Some(unreadable), false).unwrap();
        assert_eq!(worker, SkillCatalog::builtin());
        assert_eq!(load_catalog(None, true).unwrap(), SkillCatalog::builtin());
        let api = load_catalog(Some(unreadable), true).unwrap_err();
        assert!(format!("{api:#}").starts_with(KEY), "{api:#}");
    }
}
