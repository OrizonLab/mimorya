//! A skill of the platform's catalogue added to the company (ADR-233): an
//! administrator holding `skill:manage` on the whole company adds it in one
//! click, and gets the company's own skill, its first version active and its
//! evaluation cases, as if written by hand, with the time one use of it is
//! estimated to save (ADR-245). It then lives as any other: a
//! new version, a retirement, a deletion. A name the company already uses
//! is refused, as the active skills' limit is.

use mimorya_core::DomainError;
use mimorya_core::skill_catalog::SkillCatalog;
use mimorya_core::skill_rules::MAX_ACTIVE_SKILLS;
use mimorya_db::Database;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::skill_catalog::mark_from_catalog;
use mimorya_db::repositories::skill_eval_cases::{EvalCaseText, insert_eval_case};
use mimorya_db::repositories::skills::{
    NewSkill, NewSkillVersion, activate_skill_version, count_active_skills, insert_skill,
    insert_skill_version, set_skill_minutes, skill_name_taken,
};
use serde_json::json;
use uuid::Uuid;

use super::{audit_entry, begin_change};
use crate::services::AccessContext;

const PERMISSION: &str = "skill:manage";

/// Adds the skill `name` of the pack `pack`; the skill's id.
pub async fn add_catalog_skill(
    db: &Database,
    access: &AccessContext,
    catalog: &SkillCatalog,
    pack: &str,
    name: &str,
) -> anyhow::Result<Uuid> {
    access.require_tenant_wide(PERMISSION)?;
    let (pack, skill) = catalog
        .find(pack, name)
        .ok_or_else(|| DomainError::not_found("Compétence introuvable dans le catalogue"))?;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    if skill_name_taken(&mut tx, &skill.name).await? {
        return Err(DomainError::conflict(
            "Une compétence de votre entreprise porte déjà ce nom : retirez-la puis \
             supprimez-la pour ajouter celle du catalogue",
        )
        .into());
    }
    if count_active_skills(&mut tx).await? >= MAX_ACTIVE_SKILLS {
        return Err(DomainError::validation(format!(
            "Au plus {MAX_ACTIVE_SKILLS} compétences actives : retirez-en une d’abord"
        ))
        .into());
    }
    let tenant_id = access.subject.tenant_id;
    let user_id = access.subject.user_id;
    let id = insert_skill(
        &mut tx,
        NewSkill {
            tenant_id,
            name: &skill.name,
            description: &skill.description,
            created_by: user_id,
        },
    )
    .await?;
    let changelog = format!("Version {} du catalogue « {} »", skill.version, pack.title);
    let version = insert_skill_version(
        &mut tx,
        NewSkillVersion {
            tenant_id,
            skill_id: id,
            content: &skill.content,
            changelog: &changelog,
            quality_criteria: Some(&skill.quality_criteria),
            model_escalation: Some(skill.model_escalation),
            created_by: user_id,
            proposed_by_run: None,
            description: None,
        },
    )
    .await?;
    mark_from_catalog(&mut tx, id, &pack.key, version, skill.version).await?;
    // The catalogue's estimate, which the administrators may change.
    set_skill_minutes(&mut tx, id, skill.minutes_saved).await?;
    if !activate_skill_version(&mut tx, id, version, user_id).await? {
        anyhow::bail!("the version just written is not there");
    }
    for case in &skill.cases {
        let text = EvalCaseText {
            name: &case.name,
            request: &case.request,
            criteria: &case.criteria,
        };
        insert_eval_case(&mut tx, tenant_id, id, text, user_id).await?;
    }
    append_audit(
        &mut tx,
        audit_entry(access, "skill.added_from_catalog", "skill", id).metadata(json!({
            "name": skill.name,
            "pack": pack.key,
            "catalogVersion": skill.version,
            "version": version,
            "cases": skill.cases.len(),
            "qualityCriteria": skill.quality_criteria.len(),
            "modelEscalation": skill.model_escalation,
            "minutesSaved": skill.minutes_saved,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
