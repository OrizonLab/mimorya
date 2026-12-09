//! Files a person joins to a message of their conversation (ADR-262):
//! joined first, unsent, then sent with the message that names them, and
//! listed with it.

use mimorya_db::repositories::message_attachments::AttachmentRow;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

/// A file joined to a message.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MessageAttachment {
    pub id: Uuid,
    pub file_name: String,
    /// `pdf`, `docx`, `markdown`, `text`, `png`, `jpeg`, `gif` or `webp`.
    pub kind: String,
    pub byte_size: i32,
    /// A PDF's pages.
    pub page_count: Option<i32>,
    /// An image's width and height, in pixels.
    pub image_width: Option<i32>,
    pub image_height: Option<i32>,
}

impl From<&AttachmentRow> for MessageAttachment {
    fn from(row: &AttachmentRow) -> Self {
        Self {
            id: row.id,
            file_name: row.file_name.clone(),
            kind: row.kind.clone(),
            byte_size: row.byte_size,
            page_count: row.page_count,
            image_width: row.image_width,
            image_height: row.image_height,
        }
    }
}

/// `POST /attachments?name=…`, the file as body: its name.
#[derive(Debug, Clone, Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttachmentUpload {
    #[validate(length(min = 1, max = 255))]
    pub name: String,
}

/// A file joined, unsent: to send with a message within a day.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentJoined {
    pub attachment: MessageAttachment,
}
