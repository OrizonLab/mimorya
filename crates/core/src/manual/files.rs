//! The manual's files, built into the server (ADR-241): its contents and
//! each page, by key (its path under `docs/manuel`, without `.md`), in the
//! order of the contents. A page added to the manual is added here; a test
//! fails otherwise (`crates/api/tests/manual.rs`).

/// Each page's key and text.
macro_rules! pages {
    ($($key:literal),+ $(,)?) => {
        &[$(($key, include_str!(concat!("../../../../docs/manuel/", $key, ".md")))),+]
    };
}

/// The manual's contents: each page and its subject, in one line.
pub(super) const CONTENTS: &str = include_str!("../../../../docs/manuel/README.md");

pub(super) const PAGES: &[(&str, &str)] = pages![
    "utilisateur/prise-en-main",
    "utilisateur/conversations",
    "utilisateur/validations",
    "utilisateur/automatisations",
    "utilisateur/missions",
    "utilisateur/taches-planifiees",
    "utilisateur/declencheurs",
    "utilisateur/historique",
    "utilisateur/memoire",
    "utilisateur/documents",
    "utilisateur/bilan",
    "utilisateur/mon-compte",
    "utilisateur/messageries-instantanees",
    "administration/premiers-pas",
    "administration/organisation",
    "administration/utilisateurs",
    "administration/roles",
    "administration/politiques-acces",
    "administration/circuit-validation",
    "administration/partage-connaissances",
    "administration/journal-audit",
    "administration/consommation",
    "administration/modele-ia",
    "administration/connexion",
    "administration/conservation-donnees",
    "administration/registre-traitements",
    "administration/connecteurs",
    "administration/connecteurs-api-rest",
    "administration/connecteurs-messagerie",
    "administration/passerelles",
    "administration/competences",
    "glossaire",
];
