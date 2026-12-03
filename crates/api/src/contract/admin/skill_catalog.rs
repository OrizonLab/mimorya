//! The platform's catalogue of skills (`skill:manage`, ADR-233): its packs,
//! each skill with what the company holds of it, and the body that adds one
//! to the company.

use mimorya_core::skill_catalog::CatalogPack;
use mimorya_db::repositories::skill_catalog::HeldSkill;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use super::SkillStatus;
use crate::contract::stored::stored_text;
use crate::http::trimmed;

/// `GET /admin/skill-catalog`.
#[derive(Debug, Serialize, TS)]
pub struct SkillCatalog {
    pub packs: Vec<CatalogPackView>,
}

/// A pack of the catalogue: skills written for a trade.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogPackView {
    pub key: String,
    pub title: String,
    pub description: String,
    pub skills: Vec<CatalogSkillView>,
}

impl CatalogPackView {
    /// `pack`, each skill with the company's skill of its name in `held`.
    pub fn of(pack: &CatalogPack, held: &[HeldSkill]) -> anyhow::Result<Self> {
        let skills = pack
            .skills
            .iter()
            .map(|skill| {
                let held = held
                    .iter()
                    .find(|h| h.name == skill.name)
                    .map(|h| CatalogHeldSkill::of(h, pack))
                    .transpose()?;
                Ok(CatalogSkillView {
                    name: skill.name.clone(),
                    description: skill.description.clone(),
                    version: skill.version,
                    suggestion: skill.suggestion.clone(),
                    quality_criteria: skill.quality_criteria.clone(),
                    cases: i32::try_from(skill.cases.len())?,
                    model_escalation: skill.model_escalation,
                    held,
                })
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Self {
            key: pack.key.clone(),
            title: pack.title.clone(),
            description: pack.description.clone(),
            skills,
        })
    }
}

/// A skill of a pack, as the company would get it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSkillView {
    pub name: String,
    pub description: String,
    /// The catalogue's version of the skill.
    pub version: i32,
    /// A request it covers, as a person would make it.
    pub suggestion: String,
    pub quality_criteria: Vec<String>,
    /// How many evaluation cases come with it.
    pub cases: i32,
    /// Whether it asks for the company's escalation model (ADR-207).
    pub model_escalation: bool,
    /// The company's skill of that name, when it has one.
    pub held: Option<CatalogHeldSkill>,
}

/// The company's skill bearing a catalogue skill's name.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogHeldSkill {
    pub skill_id: Uuid,
    pub status: SkillStatus,
    /// Added from this pack; `false` when the company wrote a skill of
    /// that name itself.
    pub from_catalog: bool,
}

impl CatalogHeldSkill {
    fn of(held: &HeldSkill, pack: &CatalogPack) -> anyhow::Result<Self> {
        Ok(Self {
            skill_id: held.id,
            status: stored_text("skill status", &held.status)?,
            from_catalog: held.catalog_pack.as_deref() == Some(pack.key.as_str()),
        })
    }
}

/// Body of `POST /admin/skill-catalog/additions`: the skill `skill` of the
/// pack `pack`, added to the company, its version active.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkillCatalogAddition {
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 2, max = 64))]
    pub pack: String,
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 2, max = 64))]
    pub skill: String,
}
