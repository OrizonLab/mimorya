//! A connector the administration added deleted (`connector:manage`,
//! company-wide): its authorizations, the company's and each person's,
//! and the accounts linked there taken with it, their grants revoked once
//! committed (ADR-172, ADR-194); its secrets gone; the audit keeping no
//! credential of its configuration.

use mimorya_connectors::standard_mail::MAIL_SERVER;
use mimorya_core::DomainError;
use mimorya_db::repositories::account_links::take_account_links_of_connector;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::connectors::{
    ConnectorInstanceRow, delete_connector_instance, get_connector_instance,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::added_connectors::added_here;
use super::connector_authorization::{revoke, take_authorizations};
use super::connector_config::Editable;
use super::connectors::{ConnectorAdmin, PERMISSION};
use super::{audit_entry, begin_change};
use crate::services::AccessContext;
use crate::services::connectors::{client_secret_name, token_secret_name};

pub async fn delete_connector(
    admin: &ConnectorAdmin<'_>,
    access: &AccessContext,
    id: Uuid,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let mut tx = begin_change(admin.db, access, PERMISSION).await?;
    let Some(instance) = get_connector_instance(&mut tx, id).await? else {
        return Err(DomainError::not_found("Connecteur introuvable").into());
    };
    if !added_here(&instance) {
        return Err(DomainError::validation(
            "Seuls les serveurs MCP, les API REST, les applications Microsoft 365 et Google \
             Workspace et la messagerie standard ajoutés ici se suppriment ici ; désactivez \
             plutôt ce connecteur",
        )
        .into());
    }
    // Its authorizations, the company's and each person's, taken before
    // the client's secret goes.
    let declared = Editable::of(&instance).and_then(|editable| editable.oauth().cloned());
    let tenant_id = access.subject.tenant_id;
    let taken = take_authorizations(&mut tx, admin, tenant_id, id, declared.as_ref()).await?;
    // The accounts linked there, taken while it is read, their grants
    // revoked once committed where its provider revokes one (ADR-194).
    let links = take_account_links_of_connector(&mut tx, id).await?;
    let links = admin.account_links.let_go_of(&mut tx, links).await?;
    delete_connector_instance(&mut tx, id).await?;
    for secret in [token_secret_name(id), client_secret_name(id)] {
        admin.secrets.delete(&mut tx, &secret).await?;
    }
    append_audit(
        &mut tx,
        audit_entry(access, "connector.deleted", "connector", id).metadata(json!({
            "name": instance.name,
            "config": public_config(&instance),
        })),
    )
    .await?;
    tx.commit().await?;
    // The revocations' tasks started at once, before the kept instance is
    // let go: a request abandoned meanwhile leaves them going.
    let servers = async {
        if let Some(taken) = taken {
            revoke(admin, access, taken).await;
        }
    };
    let by = Some(access.subject.user_id);
    let accounts = admin.account_links.revoke(tenant_id, by, links);
    futures::join!(servers, accounts, admin.connectors.invalidate(id));
    Ok(())
}

/// What an audit entry may keep of a configuration: no environment of a
/// child process (it may carry credentials); the standard mail's servers,
/// in which no credential is kept.
fn public_config(instance: &ConnectorInstanceRow) -> Value {
    let config = &instance.config;
    if instance.connector_type == MAIL_SERVER {
        return json!({ "imap": config["imap"], "smtp": config["smtp"], "caldav": config["caldav"] });
    }
    json!({ "transport": config["transport"], "prefix": config["prefix"], "url": config["url"] })
}
