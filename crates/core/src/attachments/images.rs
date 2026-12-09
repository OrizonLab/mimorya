//! The images a message joins (ADR-262): PNG, JPEG, GIF and WebP, the
//! types the providers' models see. The platform never decodes one: it
//! checks its first bytes and reads its width and height from its header,
//! a few bytes it bounds itself, to refuse before any request what a
//! provider would refuse (too large, too wide).

use super::limits::{MAX_IMAGE_BYTES, MAX_IMAGE_SIDE};
use super::refusal::AttachmentRefusal;

const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG_MAGIC: &[u8] = b"\xFF\xD8\xFF";
const GIF_MAGICS: [&[u8]; 2] = [b"GIF87a", b"GIF89a"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl ImageKind {
    pub const ALL: [ImageKind; 4] = [Self::Png, Self::Jpeg, Self::Gif, Self::Webp];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }

    /// The media type the image is served and sent to a provider with.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }

    /// Whether `bytes` start as an image of this kind does.
    pub fn signed(self, bytes: &[u8]) -> bool {
        match self {
            Self::Png => bytes.starts_with(PNG_MAGIC),
            Self::Jpeg => bytes.starts_with(JPEG_MAGIC),
            Self::Gif => GIF_MAGICS.iter().any(|magic| bytes.starts_with(magic)),
            Self::Webp => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
        }
    }

    /// The width and height its header gives, if it can be read and gives
    /// neither as zero.
    pub fn dimensions(self, bytes: &[u8]) -> Option<(u32, u32)> {
        let (width, height) = match self {
            Self::Png => png(bytes)?,
            Self::Jpeg => jpeg(bytes)?,
            Self::Gif => (u32::from(le16(bytes, 6)?), u32::from(le16(bytes, 8)?)),
            Self::Webp => webp(bytes)?,
        };
        (width > 0 && height > 0).then_some((width, height))
    }
}

/// The image `bytes` of `kind`, checked: its width and height; refused when
/// too large, too wide or unreadable.
pub fn checked_image(kind: ImageKind, bytes: &[u8]) -> Result<(u32, u32), AttachmentRefusal> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AttachmentRefusal::ImageTooLarge);
    }
    let (width, height) = kind
        .dimensions(bytes)
        .ok_or(AttachmentRefusal::ImageUnreadable)?;
    if width > MAX_IMAGE_SIDE || height > MAX_IMAGE_SIDE {
        return Err(AttachmentRefusal::ImageTooWide);
    }
    Ok((width, height))
}

fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn le16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn le24(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at + 3)?;
    Some(u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16)
}

/// Its first chunk, `IHDR`, gives them.
fn png(bytes: &[u8]) -> Option<(u32, u32)> {
    (bytes.get(12..16)? == b"IHDR").then_some(())?;
    Some((be32(bytes, 16)?, be32(bytes, 20)?))
}

/// The frame header of its bitstream: lossy (`VP8 `), lossless (`VP8L`) or
/// extended (`VP8X`, the canvas).
fn webp(bytes: &[u8]) -> Option<(u32, u32)> {
    match bytes.get(12..16)? {
        b"VP8 " => {
            (bytes.get(23..26)? == b"\x9D\x01\x2A").then_some(())?;
            let width = u32::from(le16(bytes, 26)? & 0x3FFF);
            let height = u32::from(le16(bytes, 28)? & 0x3FFF);
            Some((width, height))
        }
        b"VP8L" => {
            (*bytes.get(20)? == 0x2F).then_some(())?;
            let bits = u32::from_le_bytes(bytes.get(21..25)?.try_into().ok()?);
            Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
        }
        b"VP8X" => Some((le24(bytes, 24)? + 1, le24(bytes, 27)? + 1)),
        _ => None,
    }
}

/// The first start of frame, found segment by segment: each step moves on,
/// the end of the bytes or of the header stops it.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        // Fill bytes before a marker.
        while *bytes.get(at + 1)? == 0xFF {
            at += 1;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            // Markers without a segment.
            0x01 | 0xD0..=0xD8 => at += 2,
            // The image data or its end, with no frame before.
            0xD9 | 0xDA => return None,
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                let height = u32::from(be16(bytes, at + 5)?);
                let width = u32::from(be16(bytes, at + 7)?);
                return Some((width, height));
            }
            _ => {
                let length = usize::from(be16(bytes, at + 2)?);
                if length < 2 {
                    return None;
                }
                at += 2 + length;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod samples {
    //! Headers of each kind, as their encoders write them.

    /// A PNG of `width` by `height`: its signature and `IHDR`.
    pub fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = super::PNG_MAGIC.to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    /// A JPEG of `width` by `height`: an APP0 segment, then a baseline frame.
    pub fn jpeg(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        bytes.extend_from_slice(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
        bytes.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
        bytes.extend_from_slice(&[0xFF, 0xD9]);
        bytes
    }

    pub fn gif(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&height.to_le_bytes());
        bytes.extend_from_slice(&[0, 0, 0]);
        bytes
    }

    /// A lossless WebP of `width` by `height`.
    pub fn webp(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2F".to_vec();
        let bits = (width - 1) | ((height - 1) << 14);
        bytes.extend_from_slice(&bits.to_le_bytes());
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::samples;
    use super::*;

    #[test]
    fn each_kind_gives_its_size_from_its_header() {
        assert_eq!(
            ImageKind::Png.dimensions(&samples::png(1568, 1176)),
            Some((1568, 1176))
        );
        assert_eq!(
            ImageKind::Jpeg.dimensions(&samples::jpeg(4032, 3024)),
            Some((4032, 3024))
        );
        assert_eq!(
            ImageKind::Gif.dimensions(&samples::gif(320, 200)),
            Some((320, 200))
        );
        assert_eq!(
            ImageKind::Webp.dimensions(&samples::webp(800, 600)),
            Some((800, 600))
        );
        let mut lossy = b"RIFF\0\0\0\0WEBPVP8 \0\0\0\0\0\0\0\x9D\x01\x2A".to_vec();
        lossy.extend_from_slice(&[0x20, 0x03, 0x58, 0x02]);
        assert_eq!(ImageKind::Webp.dimensions(&lossy), Some((800, 600)));
        let mut extended = b"RIFF\0\0\0\0WEBPVP8X\0\0\0\0\0\0\0\0".to_vec();
        extended.extend_from_slice(&[0x1F, 0x03, 0x00, 0x57, 0x02, 0x00]);
        assert_eq!(ImageKind::Webp.dimensions(&extended), Some((800, 600)));
    }

    #[test]
    fn a_jpeg_frame_is_found_past_fill_bytes_and_other_segments() {
        let mut bytes = samples::jpeg(640, 480);
        // Fill bytes before the frame's marker.
        let frame = bytes.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        bytes.splice(frame..frame, [0xFF, 0xFF]);
        assert_eq!(ImageKind::Jpeg.dimensions(&bytes), Some((640, 480)));
        // A progressive frame, after a Huffman table (not a frame).
        let mut progressive = vec![0xFF, 0xD8, 0xFF, 0xC4, 0x00, 0x04, 0, 0];
        progressive.extend_from_slice(&[0xFF, 0xC2, 0x00, 0x11, 0x08, 0x01, 0xE0, 0x02, 0x80]);
        assert_eq!(ImageKind::Jpeg.dimensions(&progressive), Some((640, 480)));
    }

    #[test]
    fn a_header_cut_short_or_without_a_frame_is_unreadable() {
        let png = samples::png(10, 10);
        for cut in 0..png.len() - 9 {
            assert_eq!(ImageKind::Png.dimensions(&png[..cut]), None, "{cut}");
        }
        let jpeg = samples::jpeg(10, 10);
        let frame = jpeg.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        for cut in 0..frame + 9 {
            assert_eq!(ImageKind::Jpeg.dimensions(&jpeg[..cut]), None, "{cut}");
        }
        // Its data before any frame; a segment that says it has no length.
        let data_first = [0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xC0];
        assert_eq!(ImageKind::Jpeg.dimensions(&data_first), None);
        let no_length = [0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x00, 0xFF, 0xC0];
        assert_eq!(ImageKind::Jpeg.dimensions(&no_length), None);
        assert_eq!(ImageKind::Png.dimensions(&samples::png(0, 10)), None);
        assert_eq!(ImageKind::Gif.dimensions(b"GIF89a\x01"), None);
        assert_eq!(ImageKind::Webp.dimensions(b"RIFF\0\0\0\0WEBPVP8Z"), None);
    }

    #[test]
    fn an_image_too_large_too_wide_or_unreadable_is_refused() {
        assert_eq!(
            checked_image(ImageKind::Png, &samples::png(8000, 8000)),
            Ok((8000, 8000))
        );
        assert_eq!(
            checked_image(ImageKind::Png, &samples::png(8001, 10)),
            Err(AttachmentRefusal::ImageTooWide)
        );
        assert_eq!(
            checked_image(ImageKind::Jpeg, &samples::jpeg(10, 8001)),
            Err(AttachmentRefusal::ImageTooWide)
        );
        let mut large = samples::png(10, 10);
        large.resize(MAX_IMAGE_BYTES + 1, 0);
        assert_eq!(
            checked_image(ImageKind::Png, &large),
            Err(AttachmentRefusal::ImageTooLarge)
        );
        assert_eq!(
            checked_image(ImageKind::Gif, b"GIF89a"),
            Err(AttachmentRefusal::ImageUnreadable)
        );
    }

    #[test]
    fn an_image_is_signed_by_its_first_bytes() {
        assert!(ImageKind::Png.signed(&samples::png(1, 1)));
        assert!(ImageKind::Jpeg.signed(&samples::jpeg(1, 1)));
        assert!(ImageKind::Gif.signed(b"GIF87a.."));
        assert!(ImageKind::Webp.signed(&samples::webp(1, 1)));
        assert!(!ImageKind::Webp.signed(b"RIFF\0\0\0\0WAVEfmt "));
        assert!(!ImageKind::Png.signed(&samples::jpeg(1, 1)));
    }
}
