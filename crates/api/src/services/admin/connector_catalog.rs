//! An application of the catalogue of connectors added to the company
//! (ADR-248): an administrator holding `connector:manage` on the whole
//! company adds its MCP server in one click, as if typed by hand, marked
//! with the application it came from, then its OAuth declared as the
//! catalogue says — the platform registering its own client, or the client
//! the administrator created at the publisher — for the company or each
//! person to authorize. A token, for an application authorized so, is
//! typed with it. What the administrator types is checked before anything
//! is created; a declaration the publisher's server refuses leaves the
//! connector added, its reason said, to be declared again from its card.

use mimorya_connectors::catalog::{CatalogAuthorization, ConnectorCatalog};
use mimorya_connectors::mcp::oauth::OAuthDeclaration;
use mimorya_core::DomainError;
use mimorya_db::repositories::catalog_connectors::{CatalogConnectorRow, catalog_connectors};
use uuid::Uuid;

use super::connector_oauth::{OAuthInput, declare_oauth};
use super::connectors::{
    CATALOG_ADDED, ConnectorAdmin, NewMcpConnector, PERMISSION, create_mcp_connector,
};
use super::oauth_client::OAuthClient;
use crate::services::AccessContext;

/// What an administrator types with an application, as it asks.
#[derive(Debug, Default)]
pub struct CatalogAdditionInput {
    pub token: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
}

/// What the platform says of the OAuth it declares, and to whom it returns.
pub struct OAuthReturnTo {
    pub redirect_uri: String,
    /// The name the publisher shows for the platform's client.
    pub client_name: String,
}

/// An application added: its connector, and its OAuth as declared, or why
/// the publisher's server refused it.
pub struct CatalogAddition {
    pub id: Uuid,
    pub declared: Option<OAuthDeclaration>,
    pub problem: Option<String>,
}

/// The company's connectors added from the catalogue.
pub async fn added_from_catalog(
    admin: &ConnectorAdmin<'_>,
    access: &AccessContext,
) -> anyhow::Result<Vec<CatalogConnectorRow>> {
    access.require_tenant_wide(PERMISSION)?;
    let mut tx = admin.db.begin(access.subject.tenant_id).await?;
    let added = catalog_connectors(&mut tx).await?;
    tx.commit().await?;
    Ok(added)
}

/// Adds the application `key` of `catalog`.
pub async fn add_catalog_connector(
    admin: &ConnectorAdmin<'_>,
    access: &AccessContext,
    catalog: &ConnectorCatalog,
    key: &str,
    input: CatalogAdditionInput,
    to: OAuthReturnTo,
) -> anyhow::Result<CatalogAddition> {
    access.require_tenant_wide(PERMISSION)?;
    let application = catalog
        .find(key)
        .ok_or_else(|| DomainError::not_found("Application introuvable dans le catalogue"))?;
    let client = typed_as_asked(&application.authorization, &input)?;
    if let Some(client) = &client {
        if let Some(problem) = client.problem() {
            return Err(DomainError::validation(problem).into());
        }
        // Nothing added that the declaration could not keep.
        if client.needs_sealing() {
            admin.secrets.require()?;
        }
    }
    if added_from_catalog(admin, access)
        .await?
        .iter()
        .any(|added| added.catalog_key == application.key)
    {
        return Err(DomainError::conflict(CATALOG_ADDED).into());
    }
    let id = create_mcp_connector(
        admin,
        access,
        NewMcpConnector {
            name: application.name.clone(),
            prefix: application.prefix.clone(),
            url: application.url.clone(),
            token: input.token,
            enabled: true,
            catalog_key: Some(application.key.clone()),
        },
    )
    .await?;
    if client.is_none() {
        return Ok(CatalogAddition {
            id,
            declared: None,
            problem: None,
        });
    }
    let declaration = OAuthInput {
        issuer: None,
        register: matches!(
            application.authorization,
            CatalogAuthorization::Registered { .. }
        ),
        client_id: input.client_id,
        client_secret: input.client_secret,
        scopes: None,
        redirect_uri: to.redirect_uri,
        client_name: to.client_name,
        holder: Some(application.authorization.holder()),
        verify_identity: None,
        replaces: None,
    };
    match declare_oauth(admin, access, id, declaration).await {
        Ok(declared) => Ok(CatalogAddition {
            id,
            declared: Some(declared),
            problem: None,
        }),
        Err(error) => match error.downcast::<DomainError>() {
            Ok(refused) => Ok(CatalogAddition {
                id,
                declared: None,
                problem: Some(refused.message),
            }),
            Err(error) => Err(error),
        },
    }
}

/// The OAuth client the application's authorization asks for, if it asks
/// for one, from what was typed; or why what was typed is not what it asks.
fn typed_as_asked(
    authorization: &CatalogAuthorization,
    input: &CatalogAdditionInput,
) -> Result<Option<OAuthClient>, DomainError> {
    let client_typed = input.client_id.is_some() || input.client_secret.is_some();
    match authorization {
        CatalogAuthorization::Token { .. } => {
            if client_typed {
                return Err(DomainError::validation(
                    "Cette application s’autorise par un jeton : aucun client OAuth à saisir",
                ));
            }
            if input.token.is_none() {
                return Err(DomainError::validation(
                    "Jeton requis : créez-le chez l’éditeur, comme le décrit la fiche",
                ));
            }
            Ok(None)
        }
        CatalogAuthorization::Registered { .. } | CatalogAuthorization::Client { .. } => {
            if input.token.is_some() {
                return Err(DomainError::validation(
                    "Cette application s’autorise par OAuth : aucun jeton à saisir",
                ));
            }
            let register = matches!(authorization, CatalogAuthorization::Registered { .. });
            OAuthClient::chosen(
                register,
                input.client_id.clone(),
                input.client_secret.clone(),
            )
            .map(Some)
        }
    }
}
