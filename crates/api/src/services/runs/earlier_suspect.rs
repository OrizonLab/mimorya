//! A run that starts where an earlier one of its conversation was held to a
//! suspect external content starts held so (ADR-257): an earlier turn's
//! answer, or a mission's earlier stage, may carry the instructions on, in
//! the history or the progress notes the run is given. Each action that acts
//! then waits for a person, saying where the content was read.

use mimorya_agent::runtime::EarlierSuspect;
use mimorya_db::Database;
use mimorya_db::repositories::runs::{RunRow, earlier_run_suspect};

/// Where the suspect content `run` starts held to was read, if one was.
pub async fn earlier_suspect(
    db: &Database,
    run: &RunRow,
) -> anyhow::Result<Option<EarlierSuspect>> {
    // A sub-agent's suspicion is its parent's; a run outside a conversation
    // has no earlier turn.
    if run.conversation_id.is_none() || run.parent_run_id.is_some() {
        return Ok(None);
    }
    let mut tx = db.begin(run.tenant_id).await?;
    let suspect = earlier_run_suspect(&mut tx, run.id).await?;
    tx.commit().await?;
    Ok(suspect.then_some(match run.mission_id {
        Some(_) => EarlierSuspect::Mission,
        None => EarlierSuspect::Conversation,
    }))
}
