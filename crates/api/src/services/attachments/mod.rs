//! Files a person joins to a message of their conversation (ADR-262):
//! joined unsent, a document read at once by the extraction process, an
//! image checked from its header, under the company's quota (`join.rs`);
//! withdrawn while unsent;
//! downloaded by their owner alone, anyone else finding none. Sent with
//! the message that names them (`runs/conversation_turn.rs`), and given to
//! the model with it (`runs/turn_files.rs`).

mod join;

use mimorya_db::Database;
use mimorya_db::repositories::message_attachments::{attachment_file, delete_unsent};
use uuid::Uuid;

pub use join::JoinFailure;

use super::AuthIdentity;
use super::documents::Extractor;

pub struct AttachmentService {
    db: Database,
    /// Shared with the company documents: the files a process reads at once
    /// are bounded together.
    extractor: Extractor,
    /// The bytes of files a company may keep joined, sent or not.
    quota_bytes: i64,
}

/// A file to download.
pub struct AttachmentFile {
    pub file_name: String,
    pub media_type: &'static str,
    /// Shown in the page itself: an image.
    pub image: bool,
    pub content: Vec<u8>,
}

impl AttachmentService {
    pub fn new(db: Database, extractor: Extractor, quota_bytes: i64) -> Self {
        Self {
            db,
            extractor,
            quota_bytes,
        }
    }

    /// Withdraws the file `id`, joined by `identity`'s person and unsent:
    /// whether it was.
    pub async fn withdraw(&self, identity: AuthIdentity, id: Uuid) -> anyhow::Result<bool> {
        let mut tx = self.db.begin(identity.tenant_id).await?;
        let withdrawn = delete_unsent(&mut tx, identity.user_id, id).await?;
        tx.commit().await?;
        Ok(withdrawn)
    }

    /// The file `id`, if `identity`'s person joined it.
    pub async fn file(
        &self,
        identity: AuthIdentity,
        id: Uuid,
    ) -> anyhow::Result<Option<AttachmentFile>> {
        let mut tx = self.db.begin(identity.tenant_id).await?;
        let file = attachment_file(&mut tx, identity.user_id, id).await?;
        tx.commit().await?;
        let Some(file) = file else {
            return Ok(None);
        };
        let Some(kind) = mimorya_core::attachments::AttachmentKind::parse(&file.kind) else {
            return Ok(None);
        };
        Ok(Some(AttachmentFile {
            file_name: file.file_name,
            media_type: kind.media_type(),
            image: kind.image().is_some(),
            content: file.content,
        }))
    }
}
