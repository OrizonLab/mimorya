//! The monthly report of the « Bilan » (ADR-247), by the periodic pass: on
//! the first working day of a month, from eight in Paris, the month just
//! ended is e-mailed, once, to who holds `value:read` on the whole company
//! and asked for it in « Mon compte », off by default; not to who asked
//! without the right, nor to who has it without asking. Its four figures
//! beside the month before, the amounts the company pays, nothing of a
//! conversation nor of a person; audited without the address. Only by a
//! process that executes runs, one at a time.

use crate::support;

use axum::http::StatusCode;
use chrono::{DateTime, Datelike, Days, Months, NaiveDate, TimeDelta, TimeZone, Utc};
use mimorya_api::mail::Mail;
use mimorya_api::services::value_report::{
    VALUE_REPORT_MAIL_SWEEP, VALUE_REPORT_MAILED, send_monthly_reports,
};
use mimorya_core::demo::{tenant, unit, user};
use mimorya_core::time_zone::PLATFORM_TIME_ZONE;
use mimorya_core::value_report::month_name;
use mimorya_core::working_days::first_working_day;
use serde_json::{Value, json};
use support::owner::owner_runs;
use support::refusals::{entries_since, latest_entry};
use support::value_report::{Request, cleared, recorded, spent};
use support::{Client, TestApi, email};

const NOTIFICATIONS: &str = "/account/notifications";
const HOURLY_COST: &str = "/admin/hourly-cost";

/// The first day of the month `months` after the one under way, in Paris:
/// the company, created now, existed through it.
fn month(months: u32) -> NaiveDate {
    let today = Utc::now().with_timezone(&PLATFORM_TIME_ZONE).date_naive();
    let first = today.with_day(1).unwrap();
    first.checked_add_months(Months::new(months)).unwrap()
}

/// `hour` in Paris on `day`.
fn paris(day: NaiveDate, hour: u32) -> DateTime<Utc> {
    let local = day.and_hms_opt(hour, 0, 0).unwrap();
    PLATFORM_TIME_ZONE
        .from_local_datetime(&local)
        .single()
        .unwrap()
        .with_timezone(&Utc)
}

/// Eight in Paris on the first working day of `month`, when its report of
/// the month before leaves.
fn report_morning(month: NaiveDate) -> DateTime<Utc> {
    paris(first_working_day(month.year(), month.month()).unwrap(), 8)
}

/// A pass of a process that executes runs at `now`: the e-mails it sent.
async fn pass(api: &TestApi, now: DateTime<Utc>) -> Vec<Mail> {
    api.app.services.runs.start_executing().unwrap();
    let before = api.mail.sent().len();
    send_monthly_reports(&api.app.services, now).await.unwrap();
    api.mail.sent()[before..].to_vec()
}

/// The months whose report left for the company, as of `month(0)`.
async fn recorded_since(api: &TestApi) -> i64 {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let recorded =
        sqlx::query_scalar("select count(*) from tenant_value_report_mailings where month >= $1")
            .bind(month(0))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    tx.commit().await.unwrap();
    recorded
}

fn subject(reported: NaiveDate) -> String {
    format!("Bilan de {} : {}", month_name(reported), tenant::NAME)
}

/// Has `client` ask for the monthly report, or not, all else as by default.
async fn ask(client: &Client<'_>, monthly_report: bool) {
    let body = json!({
        "approvals": true, "ownRuns": true, "missionEnds": true,
        "monthlyReport": monthly_report,
    });
    let set = client.put(NOTIFICATIONS, body).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());
}

/// The company as if the report due now had left, and none since: the
/// maintenance of the API under test, on today's clock, sends nothing.
async fn forget() {
    owner_runs(
        "insert into tenant_value_report_mailings (tenant_id, month) \
         values ($1, (date_trunc('month', now() at time zone 'Europe/Paris') \
         - interval '1 month')::date) \
         on conflict (tenant_id) do update set month = excluded.month",
        &[tenant::ID],
    )
    .await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_report_leaves_on_the_first_working_day_to_who_asked_for_it() {
    let api = TestApi::start_with_mailer().await;
    forget().await;
    let claire = api.sign_in(user::CLAIRE).await;
    let marc = api.sign_in(user::MARC).await;
    // Off by default; offered to who reads the company's « Bilan » only.
    let read: Value = claire.get(NOTIFICATIONS).await.json();
    assert_eq!(read["monthlyReport"], false);
    assert_eq!(read["monthlyReportOffered"], true);
    let read: Value = marc.get(NOTIFICATIONS).await.json();
    assert_eq!(read["monthlyReportOffered"], false);
    // Claire asks for it; Marc too, without the right; Paul, who has it,
    // does not.
    ask(&claire, true).await;
    ask(&marc, true).await;
    let since = latest_entry(&api).await;

    // Next month's first working day: not the days before it (the month's
    // own report not yet due), nor a minute before eight.
    let (reported, next) = (month(0), month(1));
    let morning = report_morning(next);
    let first_day = paris(next, 12);
    if first_day < morning {
        assert!(pass(&api, first_day).await.is_empty());
    }
    assert!(pass(&api, morning - TimeDelta::minutes(1)).await.is_empty());
    let sent = pass(&api, morning).await;
    let told: Vec<&str> = sent.iter().map(|mail| mail.to.as_str()).collect();
    // Neither Marc, without the right, nor Paul, who has it unasked.
    assert_eq!(told, [email(user::CLAIRE)], "{sent:?}");
    assert_eq!(sent[0].subject, subject(reported));
    // Once.
    assert!(pass(&api, morning).await.is_empty());
    let later = paris(next.checked_add_days(Days::new(20)).unwrap(), 15);
    assert!(pass(&api, later).await.is_empty());
    // The month after, on its own day.
    let sent = pass(&api, report_morning(month(2))).await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].subject, subject(next));

    // Claire stops it: the next leaves for nobody.
    ask(&claire, false).await;
    assert!(pass(&api, report_morning(month(3))).await.is_empty());

    let audit = entries_since(&api, since).await;
    assert_eq!(audit.matches(VALUE_REPORT_MAILED).count(), 2, "{audit}");
    let reported_month = reported.format("%Y-%m").to_string();
    assert!(audit.contains(&reported_month), "{audit}");
    assert!(!audit.contains(&email(user::CLAIRE)), "{audit}");
    ask(&marc, false).await;
    forget().await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_report_tells_the_month_s_four_figures_beside_the_month_before() {
    let api = TestApi::start_with_mailer().await;
    forget().await;
    cleared(tenant::ID).await;
    let claire = api.sign_in(user::CLAIRE).await;
    let paul = api.sign_in(user::PAUL).await;
    ask(&claire, true).await;
    let set = paul.put(HOURLY_COST, json!({ "euros": 60 })).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());

    // The month reported: two requests, 45 minutes said saved, and a
    // failed one, which counts for nothing; the model re-invoiced 3 dollars.
    let marc = Request::of(user::MARC, Some(unit::TECHNICAL));
    let answered = |minutes| Request {
        answer: Some(minutes),
        ..marc
    };
    let reported = month(0);
    let in_reported = paris(reported.checked_add_days(Days::new(1)).unwrap(), 10);
    recorded(&api, tenant::ID, answered(30), in_reported).await;
    recorded(&api, tenant::ID, answered(15), in_reported).await;
    let failed = Request {
        completed: false,
        ..marc
    };
    recorded(&api, tenant::ID, failed, in_reported).await;
    spent(
        &api,
        tenant::ID,
        user::MARC,
        2_000_000,
        Some(3_000_000),
        in_reported,
    )
    .await;
    // The month before it: one request, 15 minutes.
    let earlier = reported.checked_sub_months(Months::new(1)).unwrap();
    let in_earlier = paris(earlier.checked_add_days(Days::new(1)).unwrap(), 10);
    recorded(&api, tenant::ID, answered(15), in_earlier).await;

    let sent = pass(&api, report_morning(month(1))).await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    let text = &sent[0].text;
    let (this, then) = (month_name(reported), month_name(earlier));
    for line in [
        "Bonjour Claire Martin,".to_string(),
        format!("en {this}, comparé à {then}."),
        format!("Demandes traitées : 2 ({then} : 1)"),
        format!(
            "Heures gagnées, estimation : 0,8\u{a0}h, soit 45\u{a0}€ \
             ({then} : 0,3\u{a0}h, soit 15\u{a0}€)"
        ),
        format!("Coût de l’IA : 3,00 USD ({then} : 0,00 USD)"),
        format!("Coût de l’IA par heure gagnée : 4,00 USD ({then} : 0,00 USD)"),
        "/value".to_string(),
    ] {
        assert!(text.contains(&line), "{line}\n{text}");
    }
    // Nothing of a person nor of a unit.
    for name in ["Marc", "Service technique", "Autres"] {
        assert!(!text.contains(name), "{name}\n{text}");
    }

    let cleared_cost = paul.put(HOURLY_COST, json!({ "euros": null })).await;
    assert_eq!(cleared_cost.status, StatusCode::OK);
    ask(&claire, false).await;
    cleared(tenant::ID).await;
    forget().await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn without_a_relay_nothing_leaves_nor_is_recorded() {
    let api = TestApi::start().await;
    forget().await;
    let claire = api.sign_in(user::CLAIRE).await;
    ask(&claire, true).await;
    api.app.services.runs.start_executing().unwrap();
    let companies = send_monthly_reports(&api.app.services, report_morning(month(1)))
        .await
        .unwrap();
    assert_eq!(companies, 0);
    assert_eq!(recorded_since(&api).await, 0);
    ask(&claire, false).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn one_process_that_executes_runs_sends_at_a_time() {
    let api = TestApi::start_with_mailer().await;
    forget().await;
    let claire = api.sign_in(user::CLAIRE).await;
    ask(&claire, true).await;
    let morning = report_morning(month(1));
    let services = &api.app.services;
    // A process that executes no runs sends nothing.
    assert_eq!(send_monthly_reports(services, morning).await.unwrap(), 0);
    assert!(api.mail.sent().is_empty());
    assert_eq!(recorded_since(&api).await, 0);
    // Under way elsewhere: skipped, nothing sent nor recorded.
    let held = services.db.try_sweep_lock(VALUE_REPORT_MAIL_SWEEP).await;
    let held = held.unwrap().expect("free");
    assert!(pass(&api, morning).await.is_empty());
    assert_eq!(recorded_since(&api).await, 0);
    held.release().await;
    // Free again: both companies of the test base have their report
    // recorded, once, the other with nobody who asked; Claire is sent hers.
    let before = api.mail.sent().len();
    assert_eq!(send_monthly_reports(services, morning).await.unwrap(), 2);
    assert_eq!(send_monthly_reports(services, morning).await.unwrap(), 0);
    assert_eq!(api.mail.sent().len(), before + 1);
    assert_eq!(recorded_since(&api).await, 1);
    ask(&claire, false).await;
    forget().await;
}
