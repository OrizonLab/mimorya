//! Files a person joins to a message of their conversation (ADR-262):
//! joined (the file as the request's body, its name in a strict query
//! string), withdrawn while unsent, and downloaded by their owner alone, an
//! image shown in the page, a document saved. Anyone else finds none.

use axum::body::Body as RawBody;
use axum::extract::State;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderMap};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use mimorya_core::DomainError;
use mimorya_core::attachments::AttachmentRefusal;
use mimorya_core::documents::Refusal;

use super::documents::{disposition, file_body};
use crate::app::AppState;
use crate::contract::{AttachmentJoined, AttachmentUpload, Done};
use crate::http::{ApiError, ApiResult, PathId, Query};
use crate::plugins::Auth;
use crate::services::attachments::JoinFailure;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/attachments", post(join))
        .route("/attachments/{id}", delete(withdraw))
        .route("/attachments/{id}/file", get(download))
}

fn absent() -> ApiError {
    DomainError::not_found("Fichier joint introuvable").into()
}

async fn join(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(upload): Query<AttachmentUpload>,
    headers: HeaderMap,
    body: RawBody,
) -> ApiResult<(StatusCode, Json<AttachmentJoined>)> {
    let access = state.access.context(identity).await?;
    access.require("agent:use")?;
    let bytes = file_body(&headers, body).await?;
    let joined = state.attachments.join(&access, &upload.name, bytes).await;
    let attachment = joined.map_err(failed)?;
    Ok((StatusCode::CREATED, Json(AttachmentJoined { attachment })))
}

async fn withdraw(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    if state.attachments.withdraw(identity, id).await? {
        Ok(Json(Done::OK))
    } else {
        Err(absent())
    }
}

async fn download(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Response> {
    let file = state
        .attachments
        .file(identity, id)
        .await?
        .ok_or_else(absent)?;
    // An image is shown in the conversation; a document is saved.
    let how = if file.image { "inline" } else { "attachment" };
    let disposition = HeaderValue::from_str(&disposition(how, &file.file_name))
        .map_err(|error| anyhow::anyhow!("content disposition: {error}"))?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static(file.media_type)),
        (CONTENT_DISPOSITION, disposition),
    ];
    Ok((headers, file.content).into_response())
}

fn failed(failure: JoinFailure) -> ApiError {
    match failure {
        JoinFailure::Refused(refusal) => refused(refusal),
        JoinFailure::Domain(error) => error.into(),
        JoinFailure::Internal(error) => error.into(),
    }
}

/// A file refused, with its reason: too large (413), not a kind taken
/// (415), or not readable as it is (422).
fn refused(refusal: AttachmentRefusal) -> ApiError {
    let status = match refusal {
        AttachmentRefusal::ImageTooLarge | AttachmentRefusal::Document(Refusal::TooLarge) => {
            StatusCode::PAYLOAD_TOO_LARGE
        }
        AttachmentRefusal::NotAccepted
        | AttachmentRefusal::Heic
        | AttachmentRefusal::Document(Refusal::NotAccepted | Refusal::Mismatch) => {
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        }
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    ApiError::request(status, refusal.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_answers_with_its_status() {
        let status = |refusal| match refused(refusal) {
            ApiError::Request { status, .. } => status,
            _ => panic!("a refusal of the request"),
        };
        assert_eq!(
            status(AttachmentRefusal::ImageTooLarge),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            status(AttachmentRefusal::Heic),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            status(AttachmentRefusal::Document(Refusal::Mismatch)),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            status(AttachmentRefusal::ImageUnreadable),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
}
