//! How a person's interface opens (ADR-231), as they choose it, and the
//! administration's « Mise en route » shown or hidden (ADR-237).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// What the personal export holds of how the person's interface opens.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InterfaceSettings {
    /// The administration opens in its advanced view, every tab shown;
    /// otherwise in its simple one.
    pub advanced_administration: bool,
    /// The administration's « Mise en route » is hidden (ADR-237).
    pub getting_started_hidden: bool,
}

/// Body of `PUT /account/interface`: what changes, one choice at least;
/// one absent stays as chosen.
#[derive(Debug, Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InterfaceChange {
    #[serde(default)]
    #[ts(optional)]
    pub advanced_administration: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub getting_started_hidden: Option<bool>,
}
