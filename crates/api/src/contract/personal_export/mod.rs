//! The export of a person's own data (ADR-187): what the platform keeps
//! about them and what they wrote, set up or had done for them, in their
//! company, as one JSON document they download. Never a password, a token
//! nor a secret (a second factor's included); a colleague's data never.

mod account;
mod activity;
mod content;
mod links;

use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;

pub use account::{AccountRows, ExportAccount, ExportSecondFactor};
pub use activity::run_exports;
pub use content::{ConversationRows, conversation_exports};

use account::{
    ExportAbsence, ExportInvitation, ExportProvisioning, ExportScimGroup, ExportSession,
    ExportSignIn,
};
use activity::{ExportApproval, ExportDecision, ExportOutcome, ExportRun, ExportUsage};
use content::{
    ExportConversation, ExportDeliverable, ExportMemory, ExportMission, ExportTask, ExportTrigger,
};
use links::{ExportAuthorization, ExportIdentity, ExportLink, ExportMailAccount};

use super::{InterfaceSettings, NotificationSettings};
use crate::http::iso;

/// `GET /account/export`: everything exported, as of `exportedAt`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PersonalExport {
    pub exported_at: String,
    pub account: ExportAccount,
    pub notifications: NotificationSettings,
    /// How the person opens the administration (ADR-231).
    pub interface: InterfaceSettings,
    /// The sessions opened in the person's name, still kept (30 days past
    /// their end, ADR-185).
    pub sessions: Vec<ExportSession>,
    pub sign_ins: Vec<ExportSignIn>,
    pub second_factor: ExportSecondFactor,
    pub provisioning: Vec<ExportProvisioning>,
    /// The groups the company's identity provider put the person in
    /// (ADR-258).
    pub scim_groups: Vec<ExportScimGroup>,
    /// The invitation still awaiting the person, if any (ADR-027).
    pub invitation: Option<ExportInvitation>,
    pub conversations: Vec<ExportConversation>,
    pub memories: Vec<ExportMemory>,
    pub scheduled_tasks: Vec<ExportTask>,
    pub triggers: Vec<ExportTrigger>,
    pub missions: Vec<ExportMission>,
    pub deliverables: Vec<ExportDeliverable>,
    /// The runs made on the person's behalf, each with the tools it called.
    pub runs: Vec<ExportRun>,
    /// The validations asked of the person for their own runs.
    pub approvals: Vec<ExportApproval>,
    /// The decisions the person gave on others' runs: theirs alone.
    pub decisions: Vec<ExportDecision>,
    pub usage: Vec<ExportUsage>,
    /// What each request made for the person came to, and their answer on
    /// the time it saved them (ADR-245).
    pub request_outcomes: Vec<ExportOutcome>,
    pub absences: Vec<ExportAbsence>,
    pub linked_accounts: Vec<ExportLink>,
    pub messaging_identities: Vec<ExportIdentity>,
    pub server_authorizations: Vec<ExportAuthorization>,
    /// The account linked at the company's standard mail (ADR-205).
    pub mail_accounts: Vec<ExportMailAccount>,
}

impl PersonalExport {
    /// How many messages the export holds, all conversations together.
    pub fn message_count(&self) -> usize {
        self.conversations
            .iter()
            .map(|conversation| conversation.messages.len())
            .sum()
    }
}

fn iso_opt(instant: Option<DateTime<Utc>>) -> Option<String> {
    instant.as_ref().map(iso)
}
