//! The images a run gives the model, read from their files as it starts,
//! resumes or is taken up again (ADR-262): a checkpoint names each image,
//! never holds its bytes, so that a run's state stays small. An image whose
//! file is gone (its message purged by the retention, its owner's account
//! erased) stays named: the model is told it is no longer there.

use std::collections::HashMap;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mimorya_agent::llm::{LlmImage, LlmMessage};
use mimorya_db::Database;
use mimorya_db::repositories::message_attachments::attachment_images;
use uuid::Uuid;

/// Gives the images of `messages` and of `turn` their bytes.
pub async fn read_images(
    db: &Database,
    tenant_id: Uuid,
    messages: &mut [LlmMessage],
    turn: &mut [LlmImage],
) -> anyhow::Result<()> {
    let mut images: Vec<&mut LlmImage> = messages
        .iter_mut()
        .flat_map(|message| match message {
            LlmMessage::User { images, .. } => images.as_mut_slice(),
            _ => &mut [],
        })
        .chain(turn.iter_mut())
        .filter(|image| image.data.is_none())
        .collect();
    if images.is_empty() {
        return Ok(());
    }
    let mut ids: Vec<Uuid> = images.iter().map(|image| image.attachment_id).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut tx = db.begin(tenant_id).await?;
    let read = attachment_images(&mut tx, &ids).await?;
    tx.commit().await?;
    let encoded: HashMap<Uuid, Arc<str>> = read
        .into_iter()
        .map(|(id, bytes)| (id, Arc::from(STANDARD.encode(bytes))))
        .collect();
    for image in &mut images {
        image.data = encoded.get(&image.attachment_id).cloned();
    }
    Ok(())
}
