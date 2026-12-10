//! The request a run starts with, given with the files its person joined to
//! it (ADR-262): the documents of the request, and of the history it
//! replays while the detection is active, screened as any external content
//! is (ADR-213, D6), what an active detection decided of each kept; then
//! the request's put before its words, its images beside them, and those
//! of the history, their bytes read now (`images.rs`).

use mimorya_agent::llm::{LlmImage, LlmMessage};
use mimorya_agent::runtime::{
    AttachedFile, EnginePorts, JoinedScreen, screen_joined, with_attachments,
};
use mimorya_db::Database;
use mimorya_db::repositories::message_attachments::keep_screened;
use uuid::Uuid;

use super::history::Earlier;
use super::images::read_images;

pub(super) struct JoinedTurn {
    /// The conversation's history before the request.
    pub history: Vec<LlmMessage>,
    /// The request's words, its files before them.
    pub words: String,
    pub images: Vec<LlmImage>,
    pub joined: JoinedScreen,
}

/// The request `text` with its `files`, after `earlier`, their documents
/// screened by the detection of `ports`; the images of both read.
pub(super) async fn joined_turn(
    db: &Database,
    tenant_id: Uuid,
    ports: &EnginePorts,
    mut earlier: Earlier,
    text: &str,
    mut files: Vec<AttachedFile>,
) -> anyhow::Result<JoinedTurn> {
    let replayed: Vec<&mut AttachedFile> = earlier.files_mut().collect();
    let joined = screen_joined(&*ports.content_screen, &mut files, replayed).await;
    if !joined.settled.is_empty() {
        let verdicts: Vec<(Uuid, &str)> = (joined.settled.iter())
            .map(|(id, verdict)| (*id, verdict.as_str()))
            .collect();
        let mut tx = db.begin(tenant_id).await?;
        keep_screened(&mut tx, &verdicts).await?;
        tx.commit().await?;
    }
    let (words, mut images) = with_attachments(text, &files);
    let mut history = earlier.messages();
    read_images(db, tenant_id, &mut history, &mut images).await?;
    Ok(JoinedTurn {
        history,
        words,
        images,
        joined,
    })
}
