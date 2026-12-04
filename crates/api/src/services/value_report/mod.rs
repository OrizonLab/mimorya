//! The « Bilan » (ADR-246): what the platform brought the company over a
//! period, compared with the one before it, for who holds `value:read`
//! company-wide, its figures told by unit; and to each person their own,
//! never anyone else's. Drawn in one read-only snapshot of the company,
//! every count of the same instant, from what the platform recorded of
//! each request (ADR-245) and what the model cost it, the amount it pays
//! (ADR-212), at each request; never from what was asked or answered. Its
//! monthly report leaves by e-mail to who asked for it (ADR-247,
//! `monthly/`).

mod monthly;
mod reading;
mod units;

pub use monthly::{VALUE_REPORT_MAIL_SWEEP, VALUE_REPORT_MAILED, send_monthly_reports};

use chrono::{DateTime, Utc};
use mimorya_db::Database;
use uuid::Uuid;

use self::reading::{Whose, report};
use crate::contract::{ReportPeriodView, ValueReport};
use crate::services::AccessContext;
use crate::services::admin::company_hourly_cost;

/// Reading the company's « Bilan », and receiving its monthly report.
pub const VALUE_PERMISSION: &str = "value:read";

/// The company's « Bilan » for `period` at `now`, by unit, its hours in
/// euros at its hourly cost when one is set.
pub async fn company_report(
    db: &Database,
    access: &AccessContext,
    period: ReportPeriodView,
    now: DateTime<Utc>,
) -> anyhow::Result<ValueReport> {
    access.require_tenant_wide(VALUE_PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = db.begin_snapshot(tenant_id).await?;
    let hourly_cost = company_hourly_cost(&mut tx, tenant_id).await?;
    let whose = Whose::Company {
        hourly_cost,
        tree: access.org_tree(),
    };
    let drawn = report(&mut tx, whose, period, now).await?;
    tx.commit().await?;
    Ok(drawn)
}

/// The « Bilan » of the person `user_id`: their requests and the model
/// calls made for them alone, in hours (the company's hourly cost is its
/// management's figure, not shown to each person).
pub async fn own_report(
    db: &Database,
    tenant_id: Uuid,
    user_id: Uuid,
    period: ReportPeriodView,
    now: DateTime<Utc>,
) -> anyhow::Result<ValueReport> {
    let mut tx = db.begin_snapshot(tenant_id).await?;
    let drawn = report(&mut tx, Whose::Person(user_id), period, now).await?;
    tx.commit().await?;
    Ok(drawn)
}
