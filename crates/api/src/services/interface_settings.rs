//! How each person's interface opens (ADR-231): the administration in its
//! simple view or its advanced one, read with their profile and chosen by
//! themselves alone. Each change is audited.

use mimorya_db::Database;
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::interface_settings::{
    advanced_administration, set_advanced_administration,
};
use serde_json::json;

use crate::services::AccessContext;

/// Whether the signed-in person opens the advanced administration.
pub async fn own_advanced_administration(
    db: &Database,
    access: &AccessContext,
) -> anyhow::Result<bool> {
    let mut tx = db.begin(access.subject.tenant_id).await?;
    let advanced = advanced_administration(&mut tx, access.subject.user_id).await?;
    tx.commit().await?;
    Ok(advanced)
}

/// Records how the signed-in person opens the administration.
pub async fn set_own_advanced_administration(
    db: &Database,
    access: &AccessContext,
    advanced: bool,
) -> anyhow::Result<()> {
    let (tenant_id, user_id) = (access.subject.tenant_id, access.subject.user_id);
    let mut tx = db.begin(tenant_id).await?;
    set_advanced_administration(&mut tx, tenant_id, user_id, advanced).await?;
    let entry = AuditEntry::new(tenant_id, "user", "account.interface_configured", "success")
        .by_user(user_id)
        .resource("user", user_id)
        .metadata(json!({ "advancedAdministration": advanced }));
    append_audit(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(())
}
