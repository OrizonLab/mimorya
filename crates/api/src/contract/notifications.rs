//! The e-mails a person chooses to receive from the platform (ADR-094).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// The body of `PUT /account/notifications`, and what a person's export
/// tells of it: each kind of e-mail, received or not. Invitations and
/// password resets are always sent.
#[derive(Debug, Serialize, Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotificationSettings {
    /// The requests awaiting their validation, as a manager or standing in
    /// for one, and the reminders before they expire.
    pub approvals: bool,
    /// Their scheduled tasks' runs, missions' stages and hooks' runs
    /// awaiting it.
    pub own_runs: bool,
    /// The end of their missions.
    pub mission_ends: bool,
    /// The monthly report of the « Bilan » (ADR-247), sent only to who
    /// asked for it and holds `value:read` on the whole company.
    pub monthly_report: bool,
}

/// `GET /account/notifications`: what the person chose, and whether the
/// monthly report is theirs to ask for (`value:read` on the whole
/// company), its choice shown only then.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotificationChoices {
    pub approvals: bool,
    pub own_runs: bool,
    pub mission_ends: bool,
    pub monthly_report: bool,
    pub monthly_report_offered: bool,
}
