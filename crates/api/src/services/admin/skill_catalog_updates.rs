//! A newer version of the catalogue offered to a company that added the
//! skill (ADR-235): an administrator holding `skill:manage` on the whole
//! company prepares it as a draft version of the company's skill, which it
//! then evaluates and activates as any other. The version active is never
//! replaced here, and the company's cases are never changed: only those
//! of the catalogue it does not have, by name, are added, within the
//! skill's limit.

use mimorya_core::DomainError;
use mimorya_core::skill_catalog::SkillCatalog;
use mimorya_core::skill_eval_cases::MAX_CASES_PER_SKILL;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::skill_catalog::{held_skill, mark_catalog_version};
use mimorya_db::repositories::skill_eval_cases::{EvalCaseText, insert_eval_case, list_eval_cases};
use mimorya_db::repositories::skills::{NewSkillVersion, insert_skill_version};
use mimorya_db::{Database, TenantTx};
use serde_json::json;
use uuid::Uuid;

use super::{audit_entry, begin_change};
use crate::services::AccessContext;

const PERMISSION: &str = "skill:manage";

/// Prepares the catalogue's current version of the skill `name`, added from
/// the pack `pack`; the number of the draft version written.
pub async fn prepare_catalog_version(
    db: &Database,
    access: &AccessContext,
    catalog: &SkillCatalog,
    pack: &str,
    name: &str,
) -> anyhow::Result<i32> {
    access.require_tenant_wide(PERMISSION)?;
    let (pack, skill) = catalog
        .find(pack, name)
        .ok_or_else(|| DomainError::not_found("Compétence introuvable dans le catalogue"))?;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let held = held_skill(&mut tx, &skill.name)
        .await?
        .ok_or_else(|| DomainError::not_found("Votre entreprise n’a pas cette compétence"))?;
    match held.catalog_pack.as_deref() {
        Some(key) if key == pack.key => {}
        // An operator's pack since withdrawn, whose skill another pack gives.
        Some(_) => {
            return Err(DomainError::conflict(
                "Cette compétence a été ajoutée d’un autre paquet du catalogue",
            )
            .into());
        }
        None => {
            return Err(DomainError::conflict(
                "Cette compétence a été écrite par votre entreprise, pas ajoutée du catalogue",
            )
            .into());
        }
    }
    if held
        .catalog_version
        .is_some_and(|taken| taken >= skill.version)
    {
        return Err(DomainError::conflict(format!(
            "La version {} du catalogue est déjà dans cette compétence",
            skill.version
        ))
        .into());
    }
    let tenant_id = access.subject.tenant_id;
    let user_id = access.subject.user_id;
    let changelog = format!("Version {} du catalogue « {} »", skill.version, pack.title);
    let version = insert_skill_version(
        &mut tx,
        NewSkillVersion {
            tenant_id,
            skill_id: held.id,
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
    mark_catalog_version(&mut tx, held.id, version, skill.version).await?;
    let cases = skill.cases.iter().map(|case| EvalCaseText {
        name: &case.name,
        request: &case.request,
        criteria: &case.criteria,
    });
    let (added, left) = add_missing_cases(&mut tx, access, held.id, cases).await?;
    append_audit(
        &mut tx,
        audit_entry(access, "skill.catalog_version_prepared", "skill", held.id).metadata(json!({
            "name": skill.name,
            "pack": pack.key,
            "catalogVersion": skill.version,
            "previousCatalogVersion": held.catalog_version,
            "version": version,
            "casesAdded": added,
            "casesLeft": left,
            "qualityCriteria": skill.quality_criteria.len(),
            "modelEscalation": skill.model_escalation,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(version)
}

/// Adds the `cases` the skill has none of the name of, within its limit;
/// how many were added, and how many the limit left out.
async fn add_missing_cases(
    tx: &mut TenantTx,
    access: &AccessContext,
    skill_id: Uuid,
    cases: impl Iterator<Item = EvalCaseText<'_>>,
) -> anyhow::Result<(usize, usize)> {
    let held = list_eval_cases(tx, skill_id).await?;
    let mut room = usize::try_from(MAX_CASES_PER_SKILL)?.saturating_sub(held.len());
    let (mut added, mut left) = (0, 0);
    for case in cases.filter(|case| held.iter().all(|h| h.name != case.name)) {
        if room == 0 {
            left += 1;
            continue;
        }
        let tenant_id = access.subject.tenant_id;
        insert_eval_case(tx, tenant_id, skill_id, case, access.subject.user_id).await?;
        room -= 1;
        added += 1;
    }
    Ok((added, left))
}
