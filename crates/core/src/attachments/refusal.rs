//! Why a file is not joined to a message (ADR-262), in words the person
//! reads: a document's refusals are those of a deposit (ADR-095), the list
//! of what is accepted aside.

use super::limits::MAX_IMAGE_SIDE;
use crate::documents::Refusal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AttachmentRefusal {
    #[error(
        "Ce type de fichier ne se joint pas : PDF, Word (.docx), Markdown, texte, ou image \
         PNG, JPEG, GIF ou WebP."
    )]
    NotAccepted,
    #[error(
        "Une photo HEIC ne se joint pas : enregistrez-la en JPEG, ou faites-en une capture \
         d’écran."
    )]
    Heic,
    /// A document, refused as a deposit would be.
    #[error("{0}")]
    Document(Refusal),
    #[error("L’image dépasse 3,75 Mo : réduisez-la, ou faites-en une capture d’écran.")]
    ImageTooLarge,
    #[error(
        "L’image dépasse {} pixels de côté : réduisez-la.",
        grouped(MAX_IMAGE_SIDE)
    )]
    ImageTooWide,
    #[error("L’image est illisible ou endommagée.")]
    ImageUnreadable,
}

impl From<Refusal> for AttachmentRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            // The list of what is accepted is a message's, wider.
            Refusal::NotAccepted => Self::NotAccepted,
            refusal => Self::Document(refusal),
        }
    }
}

/// `number` with its thousands apart, as French writes it: « 8 000 ».
fn grouped(number: u32) -> String {
    match number {
        0..1000 => number.to_string(),
        _ => format!("{}\u{a0}{:03}", number / 1000, number % 1000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_says_what_is_accepted_or_what_to_do() {
        assert_eq!(
            AttachmentRefusal::from(Refusal::NotAccepted),
            AttachmentRefusal::NotAccepted
        );
        assert_eq!(
            AttachmentRefusal::from(Refusal::Encrypted).to_string(),
            Refusal::Encrypted.to_string()
        );
        assert!(
            AttachmentRefusal::NotAccepted
                .to_string()
                .contains("PNG, JPEG, GIF ou WebP")
        );
        assert_eq!(
            AttachmentRefusal::ImageTooWide.to_string(),
            "L’image dépasse 8\u{a0}000 pixels de côté : réduisez-la."
        );
    }
}
