//! The kinds of file a message joins (ADR-262): a document of a kind a
//! company deposits (ADR-095) or an image. Named by its extension and
//! confirmed by its first bytes, never taken from what the browser says.

use super::images::ImageKind;
use super::refusal::AttachmentRefusal;
use crate::documents::{DocumentKind, Refusal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentKind {
    /// Its text read by the extraction process, given to the model.
    Document(DocumentKind),
    /// Given to the model as it is.
    Image(ImageKind),
}

impl AttachmentKind {
    pub const ALL: [AttachmentKind; 8] = [
        Self::Document(DocumentKind::Pdf),
        Self::Document(DocumentKind::Docx),
        Self::Document(DocumentKind::Markdown),
        Self::Document(DocumentKind::Text),
        Self::Image(ImageKind::Png),
        Self::Image(ImageKind::Jpeg),
        Self::Image(ImageKind::Gif),
        Self::Image(ImageKind::Webp),
    ];

    /// As kept (`message_attachments.kind`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document(kind) => kind.as_str(),
            Self::Image(kind) => kind.as_str(),
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }

    /// The media type the file is served with.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Document(kind) => kind.media_type(),
            Self::Image(kind) => kind.media_type(),
        }
    }

    pub fn image(self) -> Option<ImageKind> {
        match self {
            Self::Image(kind) => Some(kind),
            Self::Document(_) => None,
        }
    }

    /// How the model is told what the file is.
    pub fn label(self) -> &'static str {
        match self {
            Self::Document(DocumentKind::Pdf) => "PDF",
            Self::Document(DocumentKind::Docx) => "Word",
            Self::Document(DocumentKind::Markdown) => "Markdown",
            Self::Document(DocumentKind::Text) => "texte",
            Self::Image(ImageKind::Png) => "image PNG",
            Self::Image(ImageKind::Jpeg) => "image JPEG",
            Self::Image(ImageKind::Gif) => "image GIF",
            Self::Image(ImageKind::Webp) => "image WebP",
        }
    }

    /// The kind of the file named `name` holding `bytes`: named by its
    /// extension, confirmed by its first bytes. A document whose bytes are
    /// an image's is not one: a photo renamed `.txt` is refused as such.
    pub fn recognise(name: &str, bytes: &[u8]) -> Result<Self, AttachmentRefusal> {
        let extension = name
            .rsplit_once('.')
            .map(|(_, extension)| extension.to_lowercase())
            .ok_or(AttachmentRefusal::NotAccepted)?;
        let image = match extension.as_str() {
            "png" => ImageKind::Png,
            "jpg" | "jpeg" => ImageKind::Jpeg,
            "gif" => ImageKind::Gif,
            "webp" => ImageKind::Webp,
            "heic" | "heif" => return Err(AttachmentRefusal::Heic),
            _ => {
                let document = DocumentKind::recognise(name, bytes)?;
                if ImageKind::ALL.iter().any(|image| image.signed(bytes)) {
                    return Err(AttachmentRefusal::Document(Refusal::Mismatch));
                }
                return Ok(Self::Document(document));
            }
        };
        if image.signed(bytes) {
            Ok(Self::Image(image))
        } else {
            Err(AttachmentRefusal::Document(Refusal::Mismatch))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::images::samples;
    use super::*;

    #[test]
    fn a_file_is_taken_by_its_extension_confirmed_by_its_first_bytes() {
        let photo = samples::jpeg(10, 10);
        for name in ["photo.jpg", "IMG_0001.JPEG"] {
            assert_eq!(
                AttachmentKind::recognise(name, &photo),
                Ok(AttachmentKind::Image(ImageKind::Jpeg))
            );
        }
        assert_eq!(
            AttachmentKind::recognise("capture.png", &samples::png(1, 1)),
            Ok(AttachmentKind::Image(ImageKind::Png))
        );
        assert_eq!(
            AttachmentKind::recognise("rapport.pdf", b"%PDF-1.7"),
            Ok(AttachmentKind::Document(DocumentKind::Pdf))
        );
        // A page saved as a photo, a photo named as a document.
        assert_eq!(
            AttachmentKind::recognise("faux.png", b"<html><script>"),
            Err(AttachmentRefusal::Document(Refusal::Mismatch))
        );
        assert_eq!(
            AttachmentKind::recognise("faux.png", &photo),
            Err(AttachmentRefusal::Document(Refusal::Mismatch))
        );
        assert_eq!(
            AttachmentKind::recognise("photo.txt", &photo),
            Err(AttachmentRefusal::Document(Refusal::Mismatch))
        );
    }

    #[test]
    fn what_is_not_accepted_says_so() {
        for name in ["dessin.svg", "film.mp4", "sans-extension", "tableau.xlsx"] {
            assert_eq!(
                AttachmentKind::recognise(name, b"x"),
                Err(AttachmentRefusal::NotAccepted),
                "{name}"
            );
        }
        assert_eq!(
            AttachmentKind::recognise("IMG_0002.HEIC", b"\0\0\0\x18ftypheic"),
            Err(AttachmentRefusal::Heic)
        );
        assert_eq!(
            AttachmentKind::recognise("ancien.doc", b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1"),
            Err(AttachmentRefusal::Document(Refusal::OldOrProtectedWord))
        );
    }

    #[test]
    fn a_kind_is_kept_and_read_back_by_its_name() {
        for kind in AttachmentKind::ALL {
            assert_eq!(AttachmentKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(AttachmentKind::parse("svg"), None);
        assert_eq!(
            AttachmentKind::Image(ImageKind::Webp).media_type(),
            "image/webp"
        );
    }
}
