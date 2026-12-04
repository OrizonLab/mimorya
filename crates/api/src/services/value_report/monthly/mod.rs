//! The monthly report of the « Bilan » (ADR-247). Every minute, a process
//! that executes runs, one at a time (ADR-086), looks whether a report is
//! due: from eight in the morning on the first working day of a month, in
//! the platform's time zone, that of the month just ended. Each active
//! company whose report of that month has not left then sends it, in one
//! e-mail, to each account that holds `value:read` on the whole company (as
//! its rules say now) and asked for it in « Mon compte »: the four figures
//! of the month, compared with the month before, and a link to « Bilan ».
//! Nothing of a conversation, nor of a person. The month is then recorded,
//! even for an e-mail the relay refused, and not sent again; a company
//! where nobody asked for it records it all the same, a person who asks
//! later receiving the next one. Without a relay, nothing is sent nor
//! recorded. Each e-mail is audited, without the address nor the figures.

mod mail;

use chrono::{DateTime, NaiveDate, Utc};
use mimorya_core::time_zone::month_start;
use mimorya_core::value_report::monthly_report_due;
use mimorya_db::repositories::administrators::Recipient;
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::notification_settings::monthly_report_subscribers;
use mimorya_db::repositories::org::load_authorization_data;
use mimorya_db::repositories::value_report_mailings::{
    record_value_report_mailing, value_reports_due,
};
use serde_json::json;
use uuid::Uuid;

use self::mail::{MonthlyReportMail, monthly_report_mail};
use super::VALUE_PERMISSION;
use super::reading::{Whose, report};
use crate::app::Services;
use crate::contract::{ReportPeriodView, ValueReport};
use crate::mail::Mailer;
use crate::services::admin::{company_hourly_cost, company_wide_administrators, engine_of};

/// The audited action, once per person sent the report.
pub const VALUE_REPORT_MAILED: &str = "value_report.mailed";
/// The pass's lock (ADR-086).
pub const VALUE_REPORT_MAIL_SWEEP: &str = "value-report-mails";

/// Sends the report due at `now` to who asked for it in each company where
/// it has not left; for how many companies it left. Only in a process that
/// executes runs, and one at a time.
pub async fn send_monthly_reports(
    services: &Services,
    now: DateTime<Utc>,
) -> anyhow::Result<usize> {
    let Some(mailer) = services.mailer.clone() else {
        return Ok(0);
    };
    if !services.runs.executes() {
        return Ok(0);
    }
    let Some(reported) = monthly_report_due(now) else {
        return Ok(0);
    };
    let Some(sweep) = services.db.try_sweep_lock(VALUE_REPORT_MAIL_SWEEP).await? else {
        return Ok(0);
    };
    let sent = send_all(services, mailer.as_ref(), reported, now).await;
    sweep.release().await;
    sent
}

async fn send_all(
    services: &Services,
    mailer: &dyn Mailer,
    reported: NaiveDate,
    now: DateTime<Utc>,
) -> anyhow::Result<usize> {
    let due = value_reports_due(services.db.pool(), reported, month_start(now)).await?;
    let mut left = 0;
    for tenant_id in &due {
        // One company failing leaves the others to be sent theirs.
        match send(services, mailer, *tenant_id, reported, now).await {
            Ok(()) => left += 1,
            Err(error) => tracing::warn!(
                tenant_id = %tenant_id,
                error = format!("{error:#}"),
                "Monthly report not sent to the company"
            ),
        }
    }
    Ok(left)
}

/// Sends the company's report of `reported` to who asked for it, then
/// records that it left.
async fn send(
    services: &Services,
    mailer: &dyn Mailer,
    tenant_id: Uuid,
    reported: NaiveDate,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    // Every count of the same instant, as on the screen.
    let mut tx = services.db.begin_snapshot(tenant_id).await?;
    let rules = load_authorization_data(&mut tx).await?;
    let company = rules.tenant.name.clone();
    let engine = engine_of(rules)?;
    let subscribers = monthly_report_subscribers(&mut tx).await?;
    let readers: Vec<Recipient> = if subscribers.is_empty() {
        Vec::new()
    } else {
        company_wide_administrators(&mut tx, &engine, VALUE_PERMISSION)
            .await?
            .into_iter()
            .filter(|holder| subscribers.contains(&holder.user_id))
            .collect()
    };
    let drawn = if readers.is_empty() {
        None
    } else {
        let hourly_cost = company_hourly_cost(&mut tx, tenant_id).await?;
        let whose = Whose::Company {
            hourly_cost,
            tree: engine.org_tree(),
        };
        Some(report(&mut tx, whose, ReportPeriodView::PreviousMonth, now).await?)
    };
    tx.commit().await?;
    if let Some(drawn) = &drawn {
        for reader in &readers {
            let sent = Sent {
                tenant_id,
                company: &company,
                reported,
                drawn,
            };
            if let Err(error) = tell(services, mailer, &sent, reader).await {
                tracing::warn!(
                    tenant_id = %tenant_id,
                    error = format!("{error:#}"),
                    "Monthly report not sent to a reader"
                );
            }
        }
    }
    let mut tx = services.db.begin(tenant_id).await?;
    record_value_report_mailing(&mut tx, tenant_id, reported).await?;
    tx.commit().await?;
    Ok(())
}

/// One company's report, as each reader is sent it.
struct Sent<'a> {
    tenant_id: Uuid,
    company: &'a str,
    reported: NaiveDate,
    drawn: &'a ValueReport,
}

/// Sends `reader` the report, and audits it.
async fn tell(
    services: &Services,
    mailer: &dyn Mailer,
    sent: &Sent<'_>,
    reader: &Recipient,
) -> anyhow::Result<()> {
    let config = &services.config;
    let link = format!("{}/value", config.web_origin);
    let mail = monthly_report_mail(&MonthlyReportMail {
        product: &config.brand.names.product,
        company: sent.company,
        reader: &reader.display_name,
        email: &reader.email,
        month: sent.reported,
        current: &sent.drawn.current,
        previous: &sent.drawn.previous,
        link: &link,
    });
    let outcome = match mailer.send(&mail).await {
        Ok(()) => "success",
        Err(_) => {
            tracing::warn!(tenant_id = %sent.tenant_id, "Monthly report refused by the relay");
            "failure"
        }
    };
    let month = sent.reported.format("%Y-%m").to_string();
    let entry = AuditEntry::new(sent.tenant_id, "system", VALUE_REPORT_MAILED, outcome)
        .on_behalf_of(reader.user_id)
        .metadata(json!({ "month": month }));
    let mut tx = services.db.begin(sent.tenant_id).await?;
    append_audit(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(())
}
