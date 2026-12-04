//! The controller's contact details of a company, recorded by the operator
//! for its own register as processor (ADR-244), the company named by its
//! slug: written or removed in the company's own transaction, under its
//! row-level security, with an audit entry by the `system` actor that says
//! which optional parts it has, never what any part says.

use mimorya_core::DomainError;
use mimorya_core::processing_register::{ContactInput, ControllerContact};
use mimorya_db::Database;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::controller_contacts::{
    NewControllerContact, delete_controller_contact, put_controller_contact,
};
use mimorya_db::repositories::tenants::{find_tenant_by_slug, tenant_status};
use serde_json::json;
use uuid::Uuid;

use super::system_entry;

pub(super) const UNKNOWN: &str = "Aucune entreprise ne porte ce sigle";

/// Records the contact details `input` gives for the company whose slug is
/// `slug`, replacing those it had: its identifier.
pub async fn set_controller_contact(
    db: &Database,
    slug: &str,
    input: ContactInput,
) -> anyhow::Result<Uuid> {
    let contact = ControllerContact::checked(input)?;
    let tenant_id = company(db, slug).await?;
    let mut tx = db.begin(tenant_id).await?;
    if tenant_status(&mut tx, tenant_id).await?.is_none() {
        return Err(DomainError::not_found(UNKNOWN).into());
    }
    let written = NewControllerContact {
        legal_name: &contact.legal_name,
        address: &contact.address,
        contact: &contact.contact,
        representative: contact.representative.as_deref(),
        protection_officer: contact.protection_officer.as_deref(),
    };
    put_controller_contact(&mut tx, tenant_id, &written).await?;
    let entry =
        system_entry(tenant_id, "controller_contact.set", "tenant", tenant_id).metadata(json!({
            "representative": contact.representative.is_some(),
            "protectionOfficer": contact.protection_officer.is_some(),
        }));
    append_audit(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(tenant_id)
}

/// Removes the contact details of the company whose slug is `slug`: false
/// if it had none, nothing then audited.
pub async fn clear_controller_contact(db: &Database, slug: &str) -> anyhow::Result<bool> {
    let tenant_id = company(db, slug).await?;
    let mut tx = db.begin(tenant_id).await?;
    if !delete_controller_contact(&mut tx).await? {
        return Ok(false);
    }
    let entry = system_entry(tenant_id, "controller_contact.cleared", "tenant", tenant_id);
    append_audit(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(true)
}

/// The company whose slug is `slug`, as the operator names it.
pub(super) async fn company(db: &Database, slug: &str) -> anyhow::Result<Uuid> {
    Ok(find_tenant_by_slug(db.pool(), slug.trim())
        .await?
        .ok_or_else(|| DomainError::not_found(UNKNOWN))?)
}
