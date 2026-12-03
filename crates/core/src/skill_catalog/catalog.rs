//! The catalogue a platform offers (ADR-234): its own packs, then those its
//! operator adds. An operator's pack is read as a built-in one is, and must
//! keep the catalogue whole: no key already taken, no skill whose name is
//! already another's, since a name is one skill within a company. The
//! skills a company holds from it suggest their requests on the
//! conversations' welcome (ADR-236).

use super::builtin::builtin_packs;
use super::pack::{CatalogPack, CatalogSkill};

/// Packs an operator may add.
pub const MAX_OPERATOR_PACKS: usize = 20;
/// Skills' suggestions the conversations' welcome shows (ADR-236): it keeps
/// a place for the platform's own.
pub const WELCOME_SUGGESTIONS: usize = 2;

/// The packs a company may add skills from, in the order it reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillCatalog {
    packs: Vec<CatalogPack>,
}

impl SkillCatalog {
    /// The platform's packs alone.
    pub fn builtin() -> Self {
        Self {
            packs: builtin_packs().to_vec(),
        }
    }

    /// The platform's packs, then the operator's; why one of these is
    /// refused, in French.
    pub fn with_operator_packs(operator: Vec<CatalogPack>) -> Result<Self, String> {
        if operator.len() > MAX_OPERATOR_PACKS {
            return Err(format!(
                "au plus {MAX_OPERATOR_PACKS} paquets de l’exploitant"
            ));
        }
        let mut catalog = Self::builtin();
        for pack in operator {
            catalog.admit(pack)?;
        }
        Ok(catalog)
    }

    fn admit(&mut self, pack: CatalogPack) -> Result<(), String> {
        let said = |problem: String| format!("Paquet « {} » : {problem}", pack.key);
        if self.packs.iter().any(|held| held.key == pack.key) {
            return Err(said(
                "un autre paquet du catalogue porte déjà ce nom".into(),
            ));
        }
        for skill in &pack.skills {
            if let Some(held) = self
                .packs
                .iter()
                .find(|held| held.skills.iter().any(|other| other.name == skill.name))
            {
                return Err(said(format!(
                    "la compétence « {} » est déjà celle du paquet « {} » ; un nom ne désigne \
                     qu’une compétence du catalogue",
                    skill.name, held.key
                )));
            }
        }
        self.packs.push(pack);
        Ok(())
    }

    pub fn packs(&self) -> &[CatalogPack] {
        &self.packs
    }

    /// The skill `name` of the pack `pack`, with its pack.
    pub fn find(&self, pack: &str, name: &str) -> Option<(&CatalogPack, &CatalogSkill)> {
        let pack = self.packs.iter().find(|p| p.key == pack)?;
        let skill = pack.skills.iter().find(|s| s.name == name)?;
        Some((pack, skill))
    }

    /// The catalogue's skills among `held`, each named by its pack and its
    /// name, in the catalogue's order, [`WELCOME_SUGGESTIONS`] at most
    /// (ADR-236): those whose suggestion the welcome shows. A skill added
    /// from a pack the catalogue no longer offers is none of them.
    pub fn suggested<'a>(&'a self, held: &[(&str, &str)]) -> Vec<&'a CatalogSkill> {
        self.packs
            .iter()
            .flat_map(|pack| pack.skills.iter().map(move |skill| (pack, skill)))
            .filter(|(pack, skill)| {
                held.iter()
                    .any(|(key, name)| *key == pack.key && *name == skill.name)
            })
            .map(|(_, skill)| skill)
            .take(WELCOME_SUGGESTIONS)
            .collect()
    }
}
