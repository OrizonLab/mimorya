//! A file joined to a message to come (ADR-262): named, recognised by its
//! extension confirmed by its first bytes, then an image checked from its
//! header, a document read by the extraction process, the reader of the
//! company documents (ADR-095), and kept unsent, a person keeping a bounded
//! number so, their company a bounded number of bytes, sent or not. A file
//! the process could not read is refused as unreadable, and that failure
//! audited, never with the file's name nor its text.

use axum::body::Bytes;
use mimorya_core::DomainError;
use mimorya_core::attachments::limits::MAX_UNSENT;
use mimorya_core::attachments::{AttachmentKind, AttachmentRefusal, checked_image, document_text};
use mimorya_core::documents::{DocumentKind, Refusal, file_name};
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::message_attachments::{
    NewAttachment, attachment_bytes, count_unsent, insert_attachment, lock_attachment_quota,
    lock_unsent,
};
use serde_json::json;

use super::AttachmentService;
use crate::contract::MessageAttachment;
use crate::services::AccessContext;
use crate::services::documents::ExtractionFailure;

/// Too many files joined and not sent.
pub const TOO_MANY_UNSENT: &str = "Vous avez trop de fichiers joints à des messages non \
     envoyés : envoyez votre message ou retirez-en un. Un fichier jamais envoyé est \
     supprimé au bout de 24 heures.";

/// Why a file was not joined: the file, as read; a refusal of the request;
/// or an error of the service.
#[derive(Debug)]
pub enum JoinFailure {
    Refused(AttachmentRefusal),
    Domain(DomainError),
    Internal(anyhow::Error),
}

impl From<DomainError> for JoinFailure {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl From<anyhow::Error> for JoinFailure {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(error)
    }
}

impl From<sqlx::Error> for JoinFailure {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl From<AttachmentRefusal> for JoinFailure {
    fn from(refusal: AttachmentRefusal) -> Self {
        Self::Refused(refusal)
    }
}

/// What a file holds, read.
struct Read {
    page_count: Option<i32>,
    image_size: Option<(i32, i32)>,
    text: Option<String>,
}

impl AttachmentService {
    /// Joins the file `bytes`, named `raw_name`, for `access`'s person, who
    /// may use the assistant: the file kept, unsent.
    pub async fn join(
        &self,
        access: &AccessContext,
        raw_name: &str,
        bytes: Bytes,
    ) -> Result<MessageAttachment, JoinFailure> {
        access.require("agent:use")?;
        let name = file_name(raw_name)
            .ok_or_else(|| DomainError::validation("Nom de fichier invalide"))?;
        let kind = AttachmentKind::recognise(&name, &bytes)?;
        let (tenant_id, user_id) = (access.subject.tenant_id, access.subject.user_id);
        let size = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
        self.below_bounds(access, size).await?;
        let read = match kind {
            AttachmentKind::Image(image) => {
                let (width, height) = checked_image(image, &bytes)?;
                Read {
                    page_count: None,
                    image_size: Some((side(width), side(height))),
                    text: None,
                }
            }
            AttachmentKind::Document(document) => self.read(access, document, &bytes).await?,
        };
        let mut tx = self.db.begin(tenant_id).await?;
        // Again, in the transaction that keeps it, under the person's lock,
        // then the company's.
        if lock_unsent(&mut tx, user_id).await? >= MAX_UNSENT {
            return Err(DomainError::conflict(TOO_MANY_UNSENT).into());
        }
        if lock_attachment_quota(&mut tx, tenant_id).await? + size > self.quota_bytes {
            return Err(self.quota_reached().into());
        }
        let new = NewAttachment {
            tenant_id,
            owner_user_id: user_id,
            file_name: &name,
            kind: kind.as_str(),
            page_count: read.page_count,
            image_size: read.image_size,
            text: read.text.as_deref(),
            content: &bytes,
        };
        let id = insert_attachment(&mut tx, new).await?;
        tx.commit().await?;
        Ok(MessageAttachment {
            id,
            file_name: name,
            kind: kind.as_str().to_owned(),
            byte_size: i32::try_from(bytes.len()).unwrap_or(i32::MAX),
            page_count: read.page_count,
            image_width: read.image_size.map(|(width, _)| width),
            image_height: read.image_size.map(|(_, height)| height),
        })
    }

    /// Whether a file of `size` bytes may be joined, before it is read: the
    /// person below their unsent files, the company below its quota.
    async fn below_bounds(&self, access: &AccessContext, size: i64) -> Result<(), JoinFailure> {
        let mut tx = self.db.begin(access.subject.tenant_id).await?;
        let unsent = count_unsent(&mut tx, access.subject.user_id).await?;
        let kept = attachment_bytes(&mut tx).await?;
        tx.commit().await?;
        if unsent >= MAX_UNSENT {
            return Err(DomainError::conflict(TOO_MANY_UNSENT).into());
        }
        if kept + size > self.quota_bytes {
            return Err(self.quota_reached().into());
        }
        Ok(())
    }

    /// The company's files would hold more than its quota.
    fn quota_reached(&self) -> DomainError {
        DomainError::conflict(format!(
            "Les fichiers joints aux conversations de votre entreprise occupent déjà tout \
             l’espace prévu ({} Mo). Retirez vos fichiers non envoyés, ou prévenez votre \
             administrateur.",
            self.quota_bytes / (1024 * 1024)
        ))
    }

    /// The text of the document `bytes`, read by the extraction process.
    async fn read(
        &self,
        access: &AccessContext,
        kind: DocumentKind,
        bytes: &Bytes,
    ) -> Result<Read, JoinFailure> {
        let extracted = match self.extractor.extract(kind, bytes.clone()).await {
            Ok(extracted) => extracted,
            Err(ExtractionFailure::Refused(refusal)) => return Err(refusal_of(refusal)),
            Err(ExtractionFailure::Busy) => {
                return Err(DomainError::unavailable(
                    "Trop de fichiers en cours de lecture : réessayez dans un instant",
                )
                .into());
            }
            Err(ExtractionFailure::NotStarted(error)) => {
                return Err(anyhow::anyhow!("document reader not started: {error}").into());
            }
            Err(failure @ (ExtractionFailure::TimedOut | ExtractionFailure::Failed(_))) => {
                self.audit_rejected(access, kind, bytes.len(), &failure)
                    .await?;
                return Err(refusal_of(Refusal::Unreadable));
            }
        };
        Ok(Read {
            page_count: extracted
                .paged
                .then(|| i32::try_from(extracted.pages.len()).unwrap_or(i32::MAX)),
            image_size: None,
            text: Some(document_text(&extracted)),
        })
    }

    /// Audits a file the extraction process could not read: its kind and
    /// size, and why; never its name nor its content.
    async fn audit_rejected(
        &self,
        access: &AccessContext,
        kind: DocumentKind,
        size: usize,
        failure: &ExtractionFailure,
    ) -> anyhow::Result<()> {
        let reason = match failure {
            ExtractionFailure::TimedOut => "timed_out",
            _ => "reader_failed",
        };
        let tenant_id = access.subject.tenant_id;
        let mut tx = self.db.begin(tenant_id).await?;
        let entry = AuditEntry::new(tenant_id, "user", "attachment.rejected", "failure")
            .by_user(access.subject.user_id)
            .reason(reason)
            .metadata(json!({ "kind": kind.as_str(), "bytes": size }));
        append_audit(&mut tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }
}

fn refusal_of(refusal: Refusal) -> JoinFailure {
    JoinFailure::Refused(AttachmentRefusal::from(refusal))
}

/// A side of an image, as kept: within `MAX_IMAGE_SIDE`, checked before.
fn side(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}
