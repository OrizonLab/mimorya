//! What the configuration itself holds: the master key, the brand, the
//! skill catalogue, the catalogue of connectors.

use mimorya_connectors::catalog::builtin_connectors;
use mimorya_core::skill_catalog::builtin_packs;

use super::{Finding, State};
use crate::config::AppConfig;
use crate::services::brand::{Brand, BrandImage};
use crate::services::operator_applications;
use crate::services::skill_packs::load_catalog;

pub(super) fn master_key(config: &AppConfig) -> Finding {
    const TOPIC: &str = "Clé maître";
    match config.secrets {
        Some(_) => Finding::new(
            TOPIC,
            State::Ready,
            "présente ; gardez-en une copie hors du serveur : perdue, les secrets scellés \
             sont illisibles",
        ),
        None => Finding::new(
            TOPIC,
            State::Failed,
            "absente (MIMORYA_MASTER_KEY) : aucune entreprise ne peut garder sa clé de modèle \
             ni relier un compte",
        ),
    }
}

/// The brand as the API serves it, its images read from their folder.
pub(super) fn brand(config: &AppConfig) -> Finding {
    const TOPIC: &str = "Marque";
    let brand = match Brand::load(&config.brand, true) {
        Ok(brand) => brand,
        Err(error) => return Finding::new(TOPIC, State::Failed, format!("{error:#}")),
    };
    let names = &brand.names;
    let named = if names.assistant == names.product {
        format!("« {} »", names.product)
    } else {
        format!("« {} », assistant « {} »", names.product, names.assistant)
    };
    let accent = |palette: Option<mimorya_core::brand::Palette>| {
        palette.map_or("celui de l’interface".to_string(), |p| {
            p.accent.to_string()
        })
    };
    let image = |image: &Option<BrandImage>| {
        image.as_ref().map_or("aucun".to_string(), |image| {
            format!("{} ({} octets)", image.kind.media_type(), image.bytes.len())
        })
    };
    Finding::new(
        TOPIC,
        State::Ready,
        format!(
            "{named} ; accent clair {}, sombre {} ; logo : {} ; favicon : {}",
            accent(brand.accent.light),
            accent(brand.accent.dark),
            image(&brand.logo),
            image(&brand.favicon)
        ),
    )
}

/// The skill catalogue the API offers, the operator's packs read from their
/// folder (ADR-234).
pub(super) fn skill_packs(config: &AppConfig) -> Finding {
    const TOPIC: &str = "Catalogue de compétences";
    let catalog = match load_catalog(config.skill_packs_folder.as_deref(), true) {
        Ok(catalog) => catalog,
        Err(error) => return Finding::new(TOPIC, State::Failed, format!("{error:#}")),
    };
    let platform = builtin_packs().len();
    let operator: Vec<String> = catalog.packs()[platform..]
        .iter()
        .map(|pack| {
            let skills = pack.skills.len();
            let plural = if skills > 1 { "s" } else { "" };
            format!("« {} » ({skills} compétence{plural})", pack.title)
        })
        .collect();
    let said = if operator.is_empty() {
        format!("{platform} paquets de la plateforme ; aucun de l’exploitant")
    } else {
        format!(
            "{platform} paquets de la plateforme ; de l’exploitant : {}",
            operator.join(", ")
        )
    };
    Finding::new(TOPIC, State::Ready, said)
}

/// The catalogue of connectors the API offers, the operator's applications
/// read from their folder (ADR-249).
pub(super) fn connector_catalog(config: &AppConfig) -> Finding {
    const TOPIC: &str = "Catalogue d’applications";
    let folder = config.connector_catalog_folder.as_deref();
    let catalog =
        match operator_applications::load_catalog(folder, true, Vec::new(), config.mcp_network) {
            Ok(catalog) => catalog,
            Err(error) => return Finding::new(TOPIC, State::Failed, format!("{error:#}")),
        };
    let platform = builtin_connectors().map_or(0, |entries| entries.len());
    let operator: Vec<String> = catalog.entries()[platform..]
        .iter()
        .map(|entry| format!("« {} »", entry.name))
        .collect();
    let said = if operator.is_empty() {
        format!("{platform} applications de la plateforme ; aucune de l’exploitant")
    } else {
        format!(
            "{platform} applications de la plateforme ; de l’exploitant : {}",
            operator.join(", ")
        )
    };
    Finding::new(TOPIC, State::Ready, said)
}
