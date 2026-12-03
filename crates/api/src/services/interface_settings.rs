//! How each person's interface opens (ADR-231): the administration in its
//! simple view or its advanced one, and its « Mise en route » shown or
//! hidden (ADR-237), read with their profile and chosen by themselves
//! alone. Each change is audited.

use mimorya_db::Database;
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::interface_settings::{
    InterfaceChoices, change_interface_choices, interface_choices,
};
use serde_json::json;

use crate::services::AccessContext;

/// How the signed-in person's interface opens.
pub async fn own_interface_choices(
    db: &Database,
    access: &AccessContext,
) -> anyhow::Result<InterfaceChoices> {
    let mut tx = db.begin(access.subject.tenant_id).await?;
    let chosen = interface_choices(&mut tx, access.subject.user_id).await?;
    tx.commit().await?;
    Ok(chosen)
}

/// Records what the signed-in person changes of how their interface
/// opens: `None` keeps what they chose.
pub async fn change_own_interface(
    db: &Database,
    access: &AccessContext,
    advanced: Option<bool>,
    hidden: Option<bool>,
) -> anyhow::Result<()> {
    let (tenant_id, user_id) = (access.subject.tenant_id, access.subject.user_id);
    let mut tx = db.begin(tenant_id).await?;
    change_interface_choices(&mut tx, tenant_id, user_id, advanced, hidden).await?;
    let entry = AuditEntry::new(tenant_id, "user", "account.interface_configured", "success")
        .by_user(user_id)
        .resource("user", user_id)
        .metadata(json!({ "advancedAdministration": advanced, "gettingStartedHidden": hidden }));
    append_audit(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(())
}
