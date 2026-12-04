//! The time one use of a skill is estimated to save (ADR-245), set by an
//! administrator holding `skill:manage` on the whole company: from a minute
//! to a working day, or none. A skill added from the catalogue comes with
//! the catalogue's; one the company wrote has none until it is set. The
//! requests that ended keep the time they were counted with: a change
//! counts for the next ones.

use mimorya_core::time_saved::checked_skill_minutes;
use mimorya_db::Database;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::skills::set_skill_minutes;
use serde_json::json;
use uuid::Uuid;

use super::skills::existing;
use super::{audit_entry, begin_change};
use crate::services::AccessContext;

const PERMISSION: &str = "skill:manage";

/// Sets the time one use of the skill `id` saves, or none.
pub async fn set_skill_time(
    db: &Database,
    access: &AccessContext,
    id: Uuid,
    minutes: Option<i32>,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let minutes = minutes.map(checked_skill_minutes).transpose()?;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let skill = existing(&mut tx, id).await?;
    if skill.minutes_saved == minutes {
        tx.commit().await?;
        return Ok(());
    }
    set_skill_minutes(&mut tx, id, minutes).await?;
    append_audit(
        &mut tx,
        audit_entry(access, "skill.time_saved_set", "skill", id).metadata(json!({
            "name": skill.name,
            "minutesSaved": minutes,
            "previousMinutesSaved": skill.minutes_saved,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
