//! Where the company's identity provider sends its groups through SCIM 2.0
//! (ADR-258), as it sends its accounts (`routes/scim.rs`, ADR-183): its
//! token alone proves, read first; answers and refusals are SCIM's.

use std::collections::HashMap;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;

use super::scim::{base, named, not_allowed};
use crate::app::AppState;
use crate::contract::{ScimGroup, ScimGroupList};
use crate::http::bearer;
use crate::http::scim::{ScimBody, ScimJson, ScimResult};
use crate::services::scim::{
    ScimPage, add_scim_group, list_scim_groups, patch_scim_group, read_scim_group,
    remove_scim_group, replace_scim_group, without_members,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/scim/v2/Groups",
            get(list).post(create).fallback(not_allowed),
        )
        .route(
            "/scim/v2/Groups/{id}",
            get(read)
                .put(replace)
                .patch(patch)
                .delete(remove)
                .fallback(not_allowed),
        )
}

async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> ScimResult<ScimJson<ScimGroupList>> {
    // Read once the token is (`services::scim`).
    let page = ScimPage {
        filter: query.get("filter").cloned(),
        start_index: query.get("startIndex").cloned(),
        count: query.get("count").cloned(),
        excluded_attributes: query.get("excludedAttributes").cloned(),
    };
    let list = list_scim_groups(&state.db, bearer(&headers), page, &base(&state)).await?;
    Ok(ScimJson::ok(list))
}

async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
    path: Result<Path<String>, PathRejection>,
    Query(query): Query<HashMap<String, String>>,
) -> ScimResult<ScimJson<ScimGroup>> {
    let without = without_members(query.get("excludedAttributes").map(String::as_str));
    let token = bearer(&headers);
    let group = read_scim_group(&state.db, token, named(path), without, &base(&state)).await?;
    Ok(ScimJson::ok(group))
}

async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    ScimBody(body): ScimBody,
) -> ScimResult<ScimJson<ScimGroup>> {
    let group = add_scim_group(&state.db, bearer(&headers), body, &base(&state)).await?;
    let location = group.meta.location.clone();
    Ok(ScimJson::created(group, location))
}

async fn replace(
    State(state): State<AppState>,
    headers: HeaderMap,
    path: Result<Path<String>, PathRejection>,
    ScimBody(body): ScimBody,
) -> ScimResult<ScimJson<ScimGroup>> {
    let (token, base) = (bearer(&headers), base(&state));
    let group = replace_scim_group(&state.db, token, named(path), body, &base).await?;
    Ok(ScimJson::ok(group))
}

async fn patch(
    State(state): State<AppState>,
    headers: HeaderMap,
    path: Result<Path<String>, PathRejection>,
    ScimBody(body): ScimBody,
) -> ScimResult<ScimJson<ScimGroup>> {
    let (token, base) = (bearer(&headers), base(&state));
    let group = patch_scim_group(&state.db, token, named(path), body, &base).await?;
    Ok(ScimJson::ok(group))
}

async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    path: Result<Path<String>, PathRejection>,
) -> ScimResult<StatusCode> {
    remove_scim_group(&state.db, bearer(&headers), named(path)).await?;
    Ok(StatusCode::NO_CONTENT)
}
