//! The level a company's requests start at (issue #304, ADR-240), set by
//! those who manage its access policies (`policy:manage`, company-wide)
//! among the offered levels. Each change is audited with what it replaced;
//! the company's access context, which carries its settings, is loaded
//! again in every process, so that the next request starts at it.

use mimorya_core::DomainError;
use mimorya_core::autonomy::{AutonomyLevel, COMPANY_LEVEL_KEY, OFFERED_LEVELS, company_level};
use mimorya_db::Database;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::tenant_settings::{set_tenant_setting, tenant_setting};
use serde_json::{Value, json};

use super::{audit_entry, begin_change};
use crate::services::{AccessContext, AccessService};

const PERMISSION: &str = "policy:manage";

const NOT_OFFERED: &str = "Ce niveau d’autonomie n’est pas proposé : aucun outil n’est encore \
     déclaré autonome. Choisissez « Lecture seule », « Proposition » ou « Exécution après \
     validation ».";

/// The level the company's requests start at, read from the database.
pub async fn default_autonomy(
    db: &Database,
    access: &AccessContext,
) -> anyhow::Result<AutonomyLevel> {
    access.require_tenant_wide(PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = db.begin(tenant_id).await?;
    let stored = tenant_setting(&mut tx, tenant_id, COMPANY_LEVEL_KEY).await?;
    tx.commit().await?;
    Ok(company_level(stored.as_ref().and_then(Value::as_str)))
}

/// Sets the level the company's requests start at; those under way keep
/// theirs.
pub async fn set_default_autonomy(
    db: &Database,
    access_service: &AccessService,
    access: &AccessContext,
    level: AutonomyLevel,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    if !OFFERED_LEVELS.contains(&level) {
        return Err(DomainError::validation(NOT_OFFERED).into());
    }
    let tenant_id = access.subject.tenant_id;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let stored = tenant_setting(&mut tx, tenant_id, COMPANY_LEVEL_KEY).await?;
    let previous = company_level(stored.as_ref().and_then(Value::as_str));
    set_tenant_setting(
        &mut tx,
        tenant_id,
        COMPANY_LEVEL_KEY,
        &json!(level.as_str()),
    )
    .await?;
    append_audit(
        &mut tx,
        audit_entry(access, "autonomy.updated", "tenant", tenant_id).metadata(json!({
            "defaultAutonomyLevel": level.as_str(),
            "previousDefaultAutonomyLevel": previous.as_str(),
        })),
    )
    .await?;
    tx.commit().await?;
    access_service.invalidate(tenant_id);
    Ok(())
}
