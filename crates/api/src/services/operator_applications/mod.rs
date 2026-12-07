//! The catalogue of connectors the API offers (ADR-248, ADR-249): the
//! platform's applications, then those its operator puts in the folder
//! `MIMORYA_CONNECTOR_CATALOG_DIR`, read once when the API starts. One file
//! `<key>.json` per application, written as the platform's own entries are;
//! each file read within its weight, in UTF-8, hidden files left alone. An
//! application the catalogue refuses, a stray file or a folder it cannot
//! read stops the start, said in French, as a refused skill pack does
//! (ADR-234).

use std::path::Path;

use anyhow::bail;
use mimorya_connectors::catalog::{CatalogConnector, ConnectorCatalog};
use mimorya_connectors::outbound::NetworkPolicy;

use crate::services::local_files::{read_within, visible_names};

pub const KEY: &str = "MIMORYA_CONNECTOR_CATALOG_DIR";
/// Bytes of one application's file.
pub const MAX_FILE_BYTES: u64 = 16 * 1024;
/// Applications the operator adds.
pub const MAX_APPLICATIONS: usize = 50;
const EXTENSION: &str = ".json";

/// The catalogue of a process: the operator's applications read when it
/// serves the API, which alone offers them, then `added` (the tests'
/// simulated servers), their addresses read under `network`.
pub fn load_catalog(
    folder: Option<&Path>,
    serves_http: bool,
    added: Vec<CatalogConnector>,
    network: NetworkPolicy,
) -> anyhow::Result<ConnectorCatalog> {
    let mut operator = match (folder, serves_http) {
        (Some(folder), true) => read_folder(folder)?,
        _ => Vec::new(),
    };
    operator.extend(added);
    ConnectorCatalog::new(operator, network).map_err(|problem| anyhow::anyhow!("{KEY} : {problem}"))
}

/// The applications the folder holds, in the order of their files, or why
/// it is refused.
pub fn read_folder(folder: &Path) -> anyhow::Result<Vec<CatalogConnector>> {
    let shown = folder.display();
    let names = visible_names(folder, MAX_APPLICATIONS)
        .map_err(|problem| anyhow::anyhow!("{KEY} : dossier {shown} {problem}"))?;
    // What is not an application's file is said first: a stray file among
    // fifty applications is not a fifty-first one.
    if let Some(stray) = names.iter().find(|name| !name.ends_with(EXTENSION)) {
        bail!(
            "{KEY} : « {stray} » n’est pas un fichier {EXTENSION} ; une application est un \
             fichier <clé>{EXTENSION}"
        );
    }
    if names.len() > MAX_APPLICATIONS {
        bail!("{KEY} : plus de {MAX_APPLICATIONS} applications dans {shown}");
    }
    names
        .iter()
        .map(|name| read_application(&folder.join(name), name))
        .collect()
}

/// The application of the file `name`, its key the file's.
fn read_application(path: &Path, name: &str) -> anyhow::Result<CatalogConnector> {
    let said = |problem: &str| anyhow::anyhow!("{KEY} : {name} : {problem}");
    let bytes = read_within(path, MAX_FILE_BYTES).map_err(|problem| said(&problem))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(said(&format!("plus de {} Kio", MAX_FILE_BYTES / 1024)));
    }
    let text = String::from_utf8(bytes).map_err(|_| said("texte UTF-8 attendu"))?;
    let application: CatalogConnector = serde_json::from_str(&text)
        .map_err(|error| said(&format!("application illisible ({error})")))?;
    let key = name.strip_suffix(EXTENSION).unwrap_or(name);
    if application.key != key {
        return Err(said(&format!(
            "la clé « {} » n’est pas celle que nomme le fichier, « {key} »",
            application.key
        )));
    }
    Ok(application)
}

#[cfg(test)]
mod tests;
