//! The administration's « Mise en route » (ADR-237): the steps of the
//! company's start its reader takes, in their order, and which are done.

use serde::Serialize;
use ts_rs::TS;

/// A step of the company's start, each taken by whoever holds its
/// permission on the whole company.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum GettingStartedStepView {
    /// A model its conversations may use (`settings:manage`).
    Model,
    /// A unit beneath the company in its organisation chart (`org:manage`).
    Organization,
    /// Another account than the first administrator's (`user:manage`).
    Accounts,
    /// A second account managing the accounts on the whole company
    /// (`role:manage`).
    SecondAdministrator,
    /// An active skill (`skill:manage`).
    Skills,
    /// An enabled connector (`connector:manage`).
    Connectors,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GettingStartedItem {
    pub step: GettingStartedStepView,
    /// The company's state says it is done.
    pub done: bool,
}

/// `GET /admin/getting-started`: the steps its reader takes, at least one.
#[derive(Debug, Serialize, TS)]
pub struct GettingStarted {
    pub steps: Vec<GettingStartedItem>,
}
