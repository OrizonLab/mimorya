//! The request a run starts with, given with the files its person joined to
//! it (ADR-262): its documents screened as any external content is (ADR-213,
//! D6), then put before its words; its images beside them, and those of
//! the history it replays, their bytes read now (`images.rs`).

use mimorya_agent::llm::{LlmImage, LlmMessage};
use mimorya_agent::runtime::{
    AttachedFile, EnginePorts, JoinedScreen, screen_joined, with_attachments,
};
use mimorya_db::Database;
use uuid::Uuid;

use super::images::read_images;

pub(super) struct JoinedTurn {
    /// The request's words, its files before them.
    pub words: String,
    pub images: Vec<LlmImage>,
    pub joined: JoinedScreen,
}

/// The request `text` with its `files`, screened by the detection of
/// `ports`; the images of `history` read too.
pub(super) async fn joined_turn(
    db: &Database,
    tenant_id: Uuid,
    ports: &EnginePorts,
    history: &mut [LlmMessage],
    text: &str,
    mut files: Vec<AttachedFile>,
) -> anyhow::Result<JoinedTurn> {
    let joined = screen_joined(&*ports.content_screen, &mut files).await;
    let (words, mut images) = with_attachments(text, &files);
    read_images(db, tenant_id, history, &mut images).await?;
    Ok(JoinedTurn {
        words,
        images,
        joined,
    })
}
