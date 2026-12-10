//! The files joined to the messages a run is first given (ADR-262): those
//! of its request first, then those of the earlier messages it replays, the
//! newest first, each allotted its part of the context by the domain
//! (`allot`). A document gives the first characters of its text, cut by the
//! database, with what the detection decided of it, if it did; an image is
//! named by its file, its bytes read as the run starts (`images.rs`); a
//! file the context no longer holds is named.

use std::collections::HashMap;

use mimorya_agent::llm::LlmImage;
use mimorya_agent::runtime::{Attached, AttachedFile, ScreenVerdict};
use mimorya_core::attachments::{Allotted, AttachmentKind, Weighed, allot};
use mimorya_db::TenantTx;
use mimorya_db::repositories::message_attachments::{
    AttachmentRow, attachment_texts, attachments_of_messages,
};
use uuid::Uuid;

/// The files of the messages `newest_first`, message by message, as a
/// request gives them.
pub async fn files_given(
    tx: &mut TenantTx,
    newest_first: &[Uuid],
) -> anyhow::Result<HashMap<Uuid, Vec<AttachedFile>>> {
    if newest_first.is_empty() {
        return Ok(HashMap::new());
    }
    let mut by_message: HashMap<Uuid, Vec<AttachmentRow>> = HashMap::new();
    for row in attachments_of_messages(tx, newest_first).await? {
        if let Some(message_id) = row.message_id {
            by_message.entry(message_id).or_default().push(row);
        }
    }
    let ordered: Vec<(Uuid, Vec<AttachmentRow>)> = newest_first
        .iter()
        .filter_map(|id| by_message.remove(id).map(|rows| (*id, rows)))
        .collect();
    let weighed: Vec<Vec<Weighed>> = ordered
        .iter()
        .map(|(_, rows)| rows.iter().map(weighed).collect())
        .collect();
    let allotted = allot(&weighed);
    let wanted: Vec<(Uuid, i32)> = ordered
        .iter()
        .zip(&allotted)
        .flat_map(|((_, rows), parts)| rows.iter().zip(parts))
        .filter_map(|(row, part)| Some((row.id, text_wanted(row, *part)?)))
        .collect();
    let mut texts: HashMap<Uuid, String> = match wanted.is_empty() {
        true => HashMap::new(),
        false => attachment_texts(tx, &wanted).await?.into_iter().collect(),
    };
    Ok(ordered
        .into_iter()
        .zip(allotted)
        .map(|((message_id, rows), parts)| {
            let files = rows
                .into_iter()
                .zip(parts)
                .filter_map(|(row, part)| given(row, part, &mut texts))
                .collect();
            (message_id, files)
        })
        .collect())
}

fn weighed(row: &AttachmentRow) -> Weighed {
    match row.text_chars {
        Some(chars) => Weighed::Document(usize::try_from(chars).unwrap_or(0)),
        None => Weighed::Image(usize::try_from(row.byte_size).unwrap_or(usize::MAX)),
    }
}

/// The characters of a document's text a request gives, if any.
fn text_wanted(row: &AttachmentRow, part: Allotted) -> Option<i32> {
    let total = row.text_chars?;
    match part {
        Allotted::Whole => Some(total),
        Allotted::Cut(chars) => Some(i32::try_from(chars).unwrap_or(total).min(total)),
        Allotted::Named => None,
    }
}

/// One file as a request gives it; none of a kind the platform no longer
/// knows.
fn given(
    row: AttachmentRow,
    part: Allotted,
    texts: &mut HashMap<Uuid, String>,
) -> Option<AttachedFile> {
    let kind = AttachmentKind::parse(&row.kind)?;
    let content = match (part, kind.image()) {
        (Allotted::Named, _) => Attached::Named,
        (_, Some(image)) => Attached::Image(LlmImage::named(row.id, image.media_type())),
        (_, None) => match texts.remove(&row.id) {
            Some(text) => {
                let total = usize::try_from(row.text_chars.unwrap_or(0)).unwrap_or(0);
                let omitted = total.saturating_sub(text.chars().count());
                Attached::Text {
                    text,
                    omitted,
                    screened: row.screened.as_deref().and_then(ScreenVerdict::parse),
                }
            }
            None => Attached::Named,
        },
    };
    Some(AttachedFile {
        id: row.id,
        name: row.file_name,
        label: kind.label(),
        pages: row.page_count,
        content,
    })
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    fn row(kind: &str, chars: Option<i32>) -> AttachmentRow {
        AttachmentRow {
            id: Uuid::new_v4(),
            owner_user_id: Uuid::nil(),
            message_id: Some(Uuid::nil()),
            position: Some(0),
            file_name: "f".into(),
            kind: kind.into(),
            byte_size: 1,
            page_count: None,
            image_width: chars.is_none().then_some(10),
            image_height: chars.is_none().then_some(10),
            text_chars: chars,
            screened: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn a_document_gives_what_it_is_allotted_and_an_image_its_file() {
        let document = row("pdf", Some(500));
        assert_eq!(text_wanted(&document, Allotted::Whole), Some(500));
        assert_eq!(text_wanted(&document, Allotted::Cut(200)), Some(200));
        assert_eq!(text_wanted(&document, Allotted::Named), None);
        assert_eq!(text_wanted(&row("png", None), Allotted::Whole), None);

        let mut texts = HashMap::from([(document.id, "a".repeat(200))]);
        let file = given(document, Allotted::Cut(200), &mut texts).expect("a PDF");
        assert_eq!(file.label, "PDF");
        assert!(matches!(file.content, Attached::Text { omitted: 300, .. }));

        let photo = row("jpeg", None);
        let id = photo.id;
        let file = given(photo, Allotted::Whole, &mut texts).expect("a JPEG");
        assert_eq!(
            file.content,
            Attached::Image(LlmImage::named(id, "image/jpeg"))
        );
        let named = given(row("png", None), Allotted::Named, &mut texts).expect("a PNG");
        assert_eq!(named.content, Attached::Named);
        assert!(given(row("exe", None), Allotted::Whole, &mut texts).is_none());

        // A document gives what the detection decided of it, if it did.
        let mut screened = row("markdown", Some(5));
        screened.screened = Some("suspect".into());
        texts.insert(screened.id, "Texte".into());
        let file = given(screened, Allotted::Whole, &mut texts).expect("a note");
        assert!(matches!(
            file.content,
            Attached::Text {
                screened: Some(ScreenVerdict::Suspect),
                ..
            }
        ));
    }
}
