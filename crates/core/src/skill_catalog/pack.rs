//! A pack of the catalogue read from its files (ADR-233): `pack.json` says
//! the pack's title and description and, for each skill, what the company
//! gets with it (description, welcome suggestion, quality criteria and
//! evaluation cases, the catalogue's version of it, and the time one use of
//! it is estimated to save, ADR-245); `<skill>.md` is its
//! content. Each part is checked by the rules an administrator's own skill
//! passes (`skill_rules`, its bounds included), so that a pack adds nothing
//! the administration would refuse.

use serde::Deserialize;

use crate::plain_text::canonical;
use crate::skill_eval_cases::{EvalCase, MAX_CASES_PER_SKILL, case_problem, normalized_case};
use crate::skill_quality::{criteria_problem, normalized_criteria};
use crate::skill_rules::{
    MAX_CONTENT_CHARS, MAX_DESCRIPTION_CHARS, MIN_DESCRIPTION_CHARS, content_problem, line_problem,
    name_problem, normalized_content,
};
use crate::time_saved::checked_skill_minutes;

/// The file that describes a pack.
pub const MANIFEST: &str = "pack.json";
/// Skills of one pack.
pub const MAX_SKILLS_PER_PACK: usize = 20;
/// Characters of a pack's title.
pub const MAX_TITLE_CHARS: usize = 60;
/// Characters of a pack's description.
pub const MAX_PACK_DESCRIPTION_CHARS: usize = 300;
/// Characters of a skill's welcome suggestion.
pub const MAX_SUGGESTION_CHARS: usize = 160;

/// A pack, once read and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogPack {
    /// Its folder's name, as the API names it.
    pub key: String,
    pub title: String,
    pub description: String,
    pub skills: Vec<CatalogSkill>,
}

/// A skill of a pack, as the company gets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSkill {
    pub name: String,
    pub description: String,
    /// The catalogue's version of the skill, which a newer one replaces.
    pub version: i32,
    /// A request a person could make that the skill covers, offered on the
    /// conversation's welcome.
    pub suggestion: String,
    pub content: String,
    pub quality_criteria: Vec<String>,
    pub model_escalation: bool,
    pub cases: Vec<EvalCase>,
    /// The time one use of it is estimated to save, in minutes, if the pack
    /// says it: the platform's packs always do (ADR-245).
    pub minutes_saved: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackManifest {
    title: String,
    description: String,
    skills: Vec<SkillManifest>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SkillManifest {
    name: String,
    description: String,
    version: i32,
    suggestion: String,
    quality_criteria: Vec<String>,
    #[serde(default)]
    model_escalation: bool,
    cases: Vec<CaseManifest>,
    #[serde(default)]
    minutes_saved: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseManifest {
    name: String,
    request: String,
    criteria: Vec<String>,
}

/// The pack `key` read from its `files` (name, text): its `pack.json` and
/// one `<skill>.md` per skill, nothing else. Why it is refused, in French.
pub fn read_pack(key: &str, files: &[(&str, &str)]) -> Result<CatalogPack, String> {
    let said = |problem: String| format!("Paquet « {key} » : {problem}");
    if name_problem(key).is_some() {
        return Err(said(
            "son nom s’écrit en lettres minuscules sans accent, chiffres et tirets simples".into(),
        ));
    }
    let manifest = files
        .iter()
        .find(|(name, _)| *name == MANIFEST)
        .ok_or_else(|| said(format!("le fichier {MANIFEST} manque")))?;
    let manifest: PackManifest = serde_json::from_str(manifest.1)
        .map_err(|error| said(format!("{MANIFEST} illisible ({error})")))?;
    let title = canonical(manifest.title.trim());
    let description = canonical(manifest.description.trim());
    text_problem("Titre", &title, 1, MAX_TITLE_CHARS)
        .or_else(|| text_problem("Description", &description, 1, MAX_PACK_DESCRIPTION_CHARS))
        .map_or(Ok(()), |problem| Err(said(problem)))?;
    if manifest.skills.is_empty() || manifest.skills.len() > MAX_SKILLS_PER_PACK {
        return Err(said(format!(
            "de 1 à {MAX_SKILLS_PER_PACK} compétences par paquet"
        )));
    }
    if let Some((name, _)) = files.iter().find(|(name, _)| {
        *name != MANIFEST
            && !manifest
                .skills
                .iter()
                .any(|skill| content_file(&skill.name) == *name)
    }) {
        return Err(said(format!(
            "le fichier « {name} » ne correspond à aucune de ses compétences"
        )));
    }
    let mut skills: Vec<CatalogSkill> = Vec::with_capacity(manifest.skills.len());
    for skill in manifest.skills {
        let name = skill.name.clone();
        if skills.iter().any(|read| read.name == name) {
            return Err(said(format!("la compétence « {name} » y figure deux fois")));
        }
        let content = files
            .iter()
            .find(|(file, _)| *file == content_file(&name))
            .map(|(_, text)| *text);
        let skill = read_skill(skill, content)
            .map_err(|problem| said(format!("compétence « {name} » : {problem}")))?;
        skills.push(skill);
    }
    Ok(CatalogPack {
        key: key.to_owned(),
        title,
        description,
        skills,
    })
}

/// The file that holds a skill's content.
fn content_file(name: &str) -> String {
    format!("{name}.md")
}

fn read_skill(skill: SkillManifest, content: Option<&str>) -> Result<CatalogSkill, String> {
    if let Some(problem) = name_problem(&skill.name) {
        return Err(problem);
    }
    let content = normalized_content(content.ok_or("son fichier de contenu manque")?);
    let description = canonical(skill.description.trim());
    let suggestion = canonical(skill.suggestion.trim());
    let quality_criteria = normalized_criteria(&skill.quality_criteria);
    let problem = content_problem(&content)
        .or_else(|| {
            (content.chars().count() > MAX_CONTENT_CHARS as usize)
                .then(|| format!("son contenu : {MAX_CONTENT_CHARS} caractères au plus"))
        })
        .or_else(|| {
            let (least, most) = (
                MIN_DESCRIPTION_CHARS as usize,
                MAX_DESCRIPTION_CHARS as usize,
            );
            text_problem("Description", &description, least, most)
        })
        .or_else(|| text_problem("Suggestion", &suggestion, 1, MAX_SUGGESTION_CHARS))
        .or_else(|| criteria_problem(&quality_criteria))
        .or_else(|| {
            quality_criteria
                .is_empty()
                .then(|| "au moins un critère de qualité".to_owned())
        })
        .or_else(|| (skill.version < 1).then(|| "sa version commence à 1".to_owned()))
        .or_else(|| {
            skill
                .minutes_saved
                .and_then(|minutes| checked_skill_minutes(minutes).err())
                .map(|refused| refused.message)
        });
    if let Some(problem) = problem {
        return Err(problem);
    }
    let cases = read_cases(skill.cases)?;
    Ok(CatalogSkill {
        name: skill.name,
        description,
        version: skill.version,
        suggestion,
        content,
        quality_criteria,
        model_escalation: skill.model_escalation,
        cases,
        minutes_saved: skill.minutes_saved,
    })
}

fn read_cases(cases: Vec<CaseManifest>) -> Result<Vec<EvalCase>, String> {
    let most = usize::try_from(MAX_CASES_PER_SKILL).unwrap_or(usize::MAX);
    if cases.is_empty() || cases.len() > most {
        return Err(format!("de 1 à {most} cas d’évaluation"));
    }
    let mut read: Vec<EvalCase> = Vec::with_capacity(cases.len());
    for case in cases {
        let case = normalized_case(&case.name, &case.request, &case.criteria);
        if let Some(problem) = case_problem(&case) {
            return Err(format!("cas « {} » : {problem}", case.name));
        }
        if read.iter().any(|other| other.name == case.name) {
            return Err(format!("le cas « {} » y figure deux fois", case.name));
        }
        read.push(case);
    }
    Ok(read)
}

/// Why a title, a description or a suggestion is refused: one visible line,
/// of `least` to `most` characters.
fn text_problem(field: &str, text: &str, least: usize, most: usize) -> Option<String> {
    line_problem(field, text).or_else(|| {
        (!(least..=most).contains(&text.chars().count()))
            .then(|| format!("{field} : de {least} à {most} caractères"))
    })
}
