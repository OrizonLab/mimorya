//! The catalogue of connectors (`connector:manage`, company-wide, ADR-248):
//! its applications read with the company's connectors added from it, and
//! one added in one click, its OAuth declared as the catalogue says.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use mimorya_connectors::mcp::oauth::ClientAuth;

use super::connectors::admin;
use crate::app::AppState;
use crate::contract::admin::{
    CatalogApplication, CatalogConnectorAdded, CatalogConnectorAddition, ConnectorCatalog, McpOAuth,
};
use crate::http::{ApiResult, Body};
use crate::plugins::Auth;
use crate::services::admin::{
    CatalogAdditionInput, OAuthReturnTo, add_catalog_connector, added_from_catalog,
    oauth_redirect_uri,
};
use crate::services::permission_catalog::permission_catalog;

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<ConnectorCatalog>> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let added = added_from_catalog(&admin(&state, &store, &catalog), &access).await?;
    Ok(Json(ConnectorCatalog {
        applications: state
            .connector_catalog
            .entries()
            .iter()
            .map(|application| CatalogApplication::of(application, &added))
            .collect(),
        oauth_redirect_uri: oauth_redirect_uri(&state.config.web_origin),
        secrets_available: store.available(),
    }))
}

pub async fn add(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<CatalogConnectorAddition>,
) -> ApiResult<(StatusCode, Json<CatalogConnectorAdded>)> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let input = CatalogAdditionInput {
        token: body.token.filter(|token| !token.is_empty()),
        client_id: body.client_id.filter(|id| !id.is_empty()),
        client_secret: body.client_secret.filter(|secret| !secret.is_empty()),
    };
    let to = OAuthReturnTo {
        redirect_uri: oauth_redirect_uri(&state.config.web_origin),
        client_name: state.config.brand.names.product.clone(),
    };
    let added = add_catalog_connector(
        &admin(&state, &store, &catalog),
        &access,
        &state.connector_catalog,
        &body.key,
        input,
        to,
    )
    .await?;
    // Declared, no authorization yet: the company's nor anyone's.
    let oauth = added.declared.map(|declared| {
        let has_secret = declared.client_auth != ClientAuth::None;
        McpOAuth::new(declared, has_secret, None, 0)
    });
    Ok((
        StatusCode::CREATED,
        Json(CatalogConnectorAdded {
            id: added.id,
            oauth,
            problem: added.problem,
        }),
    ))
}
