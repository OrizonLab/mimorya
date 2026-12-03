//! The packs the platform ships (ADR-233), read once from the files built
//! into it: « Tous métiers », « BTP et maintenance », « Conseil et
//! services ». A pack that fails its checks is left out; the tests read
//! every one, so that none fails.

use std::sync::LazyLock;

use super::pack::{CatalogPack, CatalogSkill, MANIFEST, read_pack};

/// A built-in pack's files, as `read_pack` takes them.
macro_rules! pack {
    ($key:literal: $($skill:literal),+) => {
        (
            $key,
            &[
                (MANIFEST, include_str!(concat!("packs/", $key, "/pack.json"))),
                $((concat!($skill, ".md"), include_str!(concat!("packs/", $key, "/", $skill, ".md")))),+
            ],
        )
    };
}

/// Each pack's key and files, in the order the catalogue shows them.
pub(super) const BUILTIN: &[(&str, &[(&str, &str)])] = &[
    pack!("tous-metiers": "compte-rendu-reunion", "reponse-email-client", "synthese-document"),
    pack!("btp-maintenance": "rapport-intervention", "preparation-chantier", "trame-devis-travaux"),
    pack!("conseil-services": "proposition-commerciale", "relance-paiement", "note-synthese-client"),
];

static PACKS: LazyLock<Vec<CatalogPack>> = LazyLock::new(|| {
    BUILTIN
        .iter()
        .filter_map(|(key, files)| read_pack(key, files).ok())
        .collect()
});

/// The built-in packs, in the order the catalogue shows them.
pub fn builtin_packs() -> &'static [CatalogPack] {
    &PACKS
}

/// The skill `name` of the built-in pack `pack`, with its pack.
pub fn find_skill(pack: &str, name: &str) -> Option<(&'static CatalogPack, &'static CatalogSkill)> {
    let pack = builtin_packs().iter().find(|p| p.key == pack)?;
    let skill = pack.skills.iter().find(|s| s.name == name)?;
    Some((pack, skill))
}
