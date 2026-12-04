//! The company's average loaded hourly cost (ADR-245), which turns the
//! hours its requests are estimated to save into euros: set, changed or
//! removed by those who manage its settings (`settings:manage`,
//! company-wide), each change audited with what it replaced. Without it,
//! only hours are shown.

use mimorya_core::time_saved::{HOURLY_COST_KEY, checked_hourly_cost, stored_hourly_cost};
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::tenant_settings::{set_tenant_setting, tenant_setting};
use mimorya_db::{Database, TenantTx};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{audit_entry, begin_change};
use crate::services::AccessContext;

const PERMISSION: &str = "settings:manage";

/// The company's hourly cost, in whole euros, if one is set: the « Bilan »
/// turns the hours saved into euros with it (ADR-246).
pub(crate) async fn company_hourly_cost(
    tx: &mut TenantTx,
    tenant_id: Uuid,
) -> anyhow::Result<Option<i32>> {
    let stored = tenant_setting(tx, tenant_id, HOURLY_COST_KEY).await?;
    Ok(stored_hourly_cost(stored.as_ref().and_then(Value::as_i64)))
}

/// The company's hourly cost, as those who set it read it.
pub async fn hourly_cost(db: &Database, access: &AccessContext) -> anyhow::Result<Option<i32>> {
    access.require_tenant_wide(PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = db.begin(tenant_id).await?;
    let euros = company_hourly_cost(&mut tx, tenant_id).await?;
    tx.commit().await?;
    Ok(euros)
}

/// Sets the company's hourly cost, or removes it.
pub async fn set_hourly_cost(
    db: &Database,
    access: &AccessContext,
    euros: Option<i32>,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let euros = euros.map(checked_hourly_cost).transpose()?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let previous = company_hourly_cost(&mut tx, tenant_id).await?;
    if previous == euros {
        tx.commit().await?;
        return Ok(());
    }
    set_tenant_setting(&mut tx, tenant_id, HOURLY_COST_KEY, &json!(euros)).await?;
    append_audit(
        &mut tx,
        audit_entry(access, "hourly_cost.updated", "tenant", tenant_id).metadata(json!({
            "hourlyCostEuros": euros,
            "previousHourlyCostEuros": previous,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
