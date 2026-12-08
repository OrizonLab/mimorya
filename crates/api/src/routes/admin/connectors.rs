//! Connectors (`connector:manage`, company-wide, ADR-025): reading them with
//! their state, trying an MCP server before adding it (ADR-050), adding it
//! over HTTPS, adding a REST API (ADR-112) whose operations an OpenAPI
//! description may offer first (ADR-114), changing any of them, the
//! company's Microsoft 365 and Google Workspace applications and its
//! standard mail too (`connector_applications`, ADR-116, ADR-121, ADR-205)
//! (address, servers, token or
//! secret, per-tool policies, activation; a REST API's token header and
//! operations), deleting it and testing it. Tokens are write-only. OAuth
//! on an MCP server: `connector_oauth` (ADR-171).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use mimorya_connectors::connector_types;
use mimorya_connectors::rest::RestConfig;
use mimorya_core::account_links::LinkKind;
use mimorya_db::repositories::account_links::count_account_links;
use mimorya_db::repositories::connectors::list_connector_instances;
use mimorya_db::repositories::mail_accounts::count_mail_accounts;
use mimorya_db::repositories::permission_uses::permission_uses;

use crate::app::AppState;
use crate::contract::admin::{
    ConnectorDetails, ConnectorTest, ConnectorTrial, ConnectorUpdate, ConnectorView, Connectors,
    DelegablePermission, GoogleWorkspaceApp, MailServerView, McpEndpoint, McpOAuth,
    Microsoft365App, NewConnector, NewRestConnector, OpenApiDescription, RestApi, RestImport,
    risks,
};
use crate::contract::{Created, Done};
use crate::http::{ApiResult, Body, PathId};
use crate::plugins::Auth;
use crate::secrets::SecretStore;
use crate::services::admin::NewRestConnector as RestInput;
use crate::services::admin::{
    ConnectorAdmin, ConnectorChanges, Editable, MailChanges, McpTrial, NewMcpConnector, OAuthSeen,
    RestChanges, TokenChange, TrialServices, create_mcp_connector, create_rest_connector,
    delete_connector, oauth_redirect_uri, read_openapi, test_connector, try_mcp_connector,
    update_connector,
};
use crate::services::connectors::token_secret_name;
use crate::services::permission_catalog::{permission_catalog, shown_catalog};

const PERMISSION: &str = "connector:manage";
pub async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<Connectors>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide(PERMISSION)?;
    let store = state.secret_store();
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let instances = list_connector_instances(&mut tx, false).await?;
    let mut views = Vec::with_capacity(instances.len());
    for i in &instances {
        let mut details = ConnectorDetails::default();
        if let Some(editable) = Editable::of(i) {
            let token_stored = store.exists(&mut tx, &token_secret_name(i.id)).await?;
            let redirect_uri = state.account_links.redirect_uri().to_string();
            match editable {
                Editable::Mcp { prefix, url, oauth } => {
                    let seen = OAuthSeen::read(&mut tx, i.id).await?;
                    // What a declaration replaces, as its form is opened on it.
                    let oauth_version = seen.version(i.config.get("oauth"));
                    let oauth = oauth.map(|declared| {
                        let stored = seen.secret_written_at.is_some();
                        McpOAuth::new(declared, stored, seen.authorization, seen.persons)
                    });
                    details.mcp = Some(McpEndpoint {
                        prefix,
                        url,
                        token_stored,
                        oauth,
                        oauth_version,
                    });
                }
                Editable::Rest(config) => {
                    details.rest = Some(RestApi {
                        operations: config.operations.iter().map(Into::into).collect(),
                        prefix: config.prefix,
                        url: config.url,
                        token_header: config.token_header,
                        token_stored,
                    });
                }
                Editable::Microsoft365(config) => {
                    details.microsoft365 = Some(Microsoft365App {
                        directory: config.directory,
                        client_id: config.client_id,
                        redirect_uri,
                        secret_stored: token_stored,
                        links: count_account_links(&mut tx, i.id).await?,
                        write_tools: config.write_tools,
                        revokes_grants: LinkKind::Microsoft365.revokes(),
                    });
                }
                Editable::MailServer(config) => {
                    let accounts = count_mail_accounts(&mut tx, i.id).await?;
                    details.mail_server = Some(MailServerView::new(config, accounts));
                }
                Editable::GoogleWorkspace(config) => {
                    details.google_workspace = Some(GoogleWorkspaceApp {
                        client_id: config.client_id,
                        redirect_uri,
                        secret_stored: token_stored,
                        links: count_account_links(&mut tx, i.id).await?,
                        write_tools: config.write_tools,
                        revokes_grants: LinkKind::GoogleWorkspace.revokes(),
                    });
                }
            }
        }
        views.push(ConnectorView::from_row(i, details)?);
    }
    let uses = permission_uses(&mut tx).await?;
    tx.commit().await?;
    let types = connector_types()
        .iter()
        .map(|c| (&c.info()).into())
        .collect();
    // What a tool policy may require: permissions an agent can hold.
    let permissions = shown_catalog(&uses)
        .iter()
        .filter(|p| p.delegable)
        .map(|p| DelegablePermission {
            permission: p.permission.into(),
            label: p.label.into(),
        })
        .collect();
    Ok(Json(Connectors {
        instances: views,
        types,
        permissions,
        risks: risks(),
        secrets_available: store.available(),
        allow_private_network: state.connectors.network().allow_private_network,
        oauth_redirect_uri: oauth_redirect_uri(&state.config.web_origin),
    }))
}

pub(crate) fn admin<'a>(
    state: &'a AppState,
    store: &'a SecretStore,
    catalog: &'a [mimorya_core::authz::PermissionInfo],
) -> ConnectorAdmin<'a> {
    ConnectorAdmin {
        db: &state.db,
        connectors: &state.connectors,
        secrets: store,
        catalog,
        account_links: &state.account_links,
    }
}

pub async fn create(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NewConnector>,
) -> ApiResult<(StatusCode, Json<Created>)> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let input = NewMcpConnector {
        name: body.name,
        prefix: body.prefix,
        url: body.url,
        token: body.token.filter(|t| !t.is_empty()),
        enabled: body.enabled.unwrap_or(true),
        catalog_key: None,
    };
    let id = create_mcp_connector(&admin(&state, &store, &catalog), &access, input).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// A REST API and its operations (ADR-112).
pub async fn create_rest(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NewRestConnector>,
) -> ApiResult<(StatusCode, Json<Created>)> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let input = RestInput {
        name: body.name,
        config: RestConfig {
            prefix: body.prefix,
            url: body.url,
            token_header: body.token_header.filter(|h| !h.is_empty()),
            operations: body.operations.into_iter().map(Into::into).collect(),
        },
        token: body.token.filter(|t| !t.is_empty()),
        enabled: body.enabled.unwrap_or(true),
    };
    let id = create_rest_connector(&admin(&state, &store, &catalog), &access, input).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

/// The operations an OpenAPI description offers (ADR-114); nothing stored.
pub async fn import_rest(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<OpenApiDescription>,
) -> ApiResult<Json<RestImport>> {
    let access = state.access.context(identity).await?;
    Ok(Json(read_openapi(&access, body.document).await?.into()))
}

pub async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<ConnectorUpdate>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let changes = ConnectorChanges {
        name: body.name,
        enabled: body.enabled,
        url: body.url,
        token: body
            .token
            .map(|token| match token.filter(|t| !t.is_empty()) {
                Some(value) => TokenChange::Replace(value),
                None => TokenChange::Remove,
            }),
        tool_policies: body.tool_policies.map(|policies| {
            policies
                .into_iter()
                .map(|(tool, policy)| (tool, policy.into()))
                .collect()
        }),
        rest: (body.token_header.is_some() || body.operations.is_some()).then(|| RestChanges {
            token_header: body.token_header,
            operations: body
                .operations
                .map(|operations| operations.into_iter().map(Into::into).collect()),
        }),
        write_tools: body.write_tools,
        mail: (body.imap.is_some() || body.smtp.is_some() || body.caldav.is_some()).then(|| {
            MailChanges {
                imap: body.imap.map(Into::into),
                smtp: body.smtp.map(Into::into),
                caldav: body.caldav,
                accounts_let_go: body.mail_accounts_let_go.unwrap_or(0),
            }
        }),
    };
    update_connector(&admin(&state, &store, &catalog), &access, id, changes).await?;
    Ok(Json(Done::OK))
}

pub async fn remove(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    delete_connector(&admin(&state, &store, &catalog), &access, id).await?;
    Ok(Json(Done::OK))
}

pub async fn test(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<ConnectorTest>> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let applications = &state.connector_catalog;
    let outcome =
        test_connector(&admin(&state, &store, &catalog), &access, id, applications).await?;
    Ok(Json((&outcome).into()))
}

/// An MCP server tried before it is added: nothing is stored (ADR-050).
pub async fn trial(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<ConnectorTrial>,
) -> ApiResult<Json<ConnectorTest>> {
    let access = state.access.context(identity).await?;
    let services = TrialServices {
        db: state.db.clone(),
        connectors: state.connectors.clone(),
        background: state.background.clone(),
    };
    let trial = McpTrial {
        prefix: body.prefix,
        url: body.url,
        token: body.token.filter(|t| !t.is_empty()),
    };
    let outcome = try_mcp_connector(services, &access, trial).await?;
    Ok(Json((&outcome).into()))
}
