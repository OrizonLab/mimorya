//! The operator's packs folder (`MIMORYA_SKILL_PACKS_DIR`, ADR-234): one
//! folder per pack, named as the pack's key, holding its `pack.json` and one
//! `<skill>.md` per skill, as the platform's own packs are written. Each
//! file is read within its weight, the whole folder within its own, and in
//! UTF-8; hidden files (`.DS_Store`…) are left alone.

use std::fs;
use std::path::Path;

use anyhow::bail;
use mimorya_core::skill_catalog::{
    CatalogPack, MANIFEST, MAX_OPERATOR_PACKS, MAX_SKILLS_PER_PACK, read_pack,
};

use crate::services::local_files::{read_within, visible_names};

pub const KEY: &str = "MIMORYA_SKILL_PACKS_DIR";
/// Bytes of one file of a pack.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// Bytes of all the folder's files together.
const MAX_FOLDER_BYTES: u64 = 8 * 1024 * 1024;

/// The packs the folder holds, in the order of their names, or why it is
/// refused.
pub fn read_folder(folder: &Path) -> anyhow::Result<Vec<CatalogPack>> {
    let shown = folder.display();
    let names = visible_names(folder)
        .map_err(|problem| anyhow::anyhow!("{KEY} : dossier {shown} {problem}"))?;
    if names.len() > MAX_OPERATOR_PACKS {
        bail!(
            "{KEY} : {} paquets dans {shown} ; au plus {MAX_OPERATOR_PACKS}",
            names.len()
        );
    }
    let mut budget = MAX_FOLDER_BYTES;
    let mut packs = Vec::with_capacity(names.len());
    for name in names {
        let path = folder.join(&name);
        if !fs::metadata(&path).is_ok_and(|kind| kind.is_dir()) {
            bail!(
                "{KEY} : « {name} » n’est pas un dossier ; un paquet est un dossier qui \
                 contient son {MANIFEST} et un fichier .md par compétence"
            );
        }
        let files = read_files(&path, &name, &mut budget)?;
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(file, text)| (file.as_str(), text.as_str()))
            .collect();
        packs.push(
            read_pack(&name, &files).map_err(|problem| anyhow::anyhow!("{KEY} : {problem}"))?,
        );
    }
    Ok(packs)
}

/// The pack `name`'s files, each as text, taken from `budget`.
fn read_files(path: &Path, name: &str, budget: &mut u64) -> anyhow::Result<Vec<(String, String)>> {
    let names = visible_names(path)
        .map_err(|problem| anyhow::anyhow!("{KEY} : dossier {name} {problem}"))?;
    let most = MAX_SKILLS_PER_PACK + 1;
    if names.len() > most {
        bail!(
            "{KEY} : {name} : {} fichiers ; au plus {most}, son {MANIFEST} et un fichier par \
             compétence",
            names.len()
        );
    }
    let mut files = Vec::with_capacity(names.len());
    for file in names {
        let said = |problem: &str| anyhow::anyhow!("{KEY} : {name}/{file} : {problem}");
        let bytes =
            read_within(&path.join(&file), MAX_FILE_BYTES).map_err(|problem| said(&problem))?;
        let weight = bytes.len() as u64;
        if weight > MAX_FILE_BYTES {
            return Err(said(&format!("plus de {} Kio", MAX_FILE_BYTES / 1024)));
        }
        *budget = budget.checked_sub(weight).ok_or_else(|| {
            anyhow::anyhow!(
                "{KEY} : plus de {} Mio de fichiers en tout",
                MAX_FOLDER_BYTES / (1024 * 1024)
            )
        })?;
        let text = String::from_utf8(bytes).map_err(|_| said("texte UTF-8 attendu"))?;
        files.push((file, text));
    }
    Ok(files)
}

#[cfg(test)]
mod tests;
