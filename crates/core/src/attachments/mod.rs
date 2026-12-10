//! Files a person joins to a message of a conversation (ADR-262): documents,
//! read as a company's are (PDF, Word, Markdown, text, ADR-095), and photos
//! or images (PNG, JPEG, GIF, WebP) that the model sees. How each is
//! recognised (`kinds`), an image's size read from its header alone, never
//! decoded (`images`), the limits they keep to (`limits`), why one is
//! refused (`refusal`), a document's text as kept (`text`), and what of
//! them a request gives the model (`allotment`). Pure: a document is read by the extraction process, an
//! image by the model's provider.

mod allotment;
mod images;
mod kinds;
pub mod limits;
mod refusal;
mod text;

pub use allotment::{Allotted, Weighed, allot};
pub use images::{ImageKind, checked_image};
pub use kinds::AttachmentKind;
pub use refusal::AttachmentRefusal;
pub use text::document_text;
