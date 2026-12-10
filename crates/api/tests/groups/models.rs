//! The API's tests of the model, its supply and the value it brings (ADR-263):
//! one test binary for these files, each a module of it, its tests starting on
//! a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../evaluation_limits.rs"]
mod evaluation_limits;
#[path = "../model_escalation.rs"]
mod model_escalation;
#[path = "../model_escalation_advisor.rs"]
mod model_escalation_advisor;
#[path = "../model_escalation_router.rs"]
mod model_escalation_router;
#[path = "../model_escalation_runs.rs"]
mod model_escalation_runs;
#[path = "../model_escalation_spending.rs"]
mod model_escalation_spending;
#[path = "../model_presets.rs"]
mod model_presets;
#[path = "../model_supply.rs"]
mod model_supply;
#[path = "../model_supply_advisor.rs"]
mod model_supply_advisor;
#[path = "../model_supply_alert_recipients.rs"]
mod model_supply_alert_recipients;
#[path = "../model_supply_alerts.rs"]
mod model_supply_alerts;
#[path = "../model_supply_charged.rs"]
mod model_supply_charged;
#[path = "../model_supply_charges.rs"]
mod model_supply_charges;
#[path = "../model_supply_escalation.rs"]
mod model_supply_escalation;
#[path = "../model_supply_escalation_keys.rs"]
mod model_supply_escalation_keys;
#[path = "../model_supply_held_back.rs"]
mod model_supply_held_back;
#[path = "../model_supply_limits.rs"]
mod model_supply_limits;
#[path = "../model_supply_view.rs"]
mod model_supply_view;
#[path = "../time_saved.rs"]
mod time_saved;
#[path = "../time_saved_settings.rs"]
mod time_saved_settings;
#[path = "../value_report.rs"]
mod value_report;
#[path = "../value_report_mail.rs"]
mod value_report_mail;
