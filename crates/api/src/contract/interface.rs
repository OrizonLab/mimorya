//! How a person's interface opens (ADR-231), as they choose it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// `PUT /account/interface`, and what the personal export holds of it.
#[derive(Debug, Serialize, Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InterfaceSettings {
    /// The administration opens in its advanced view, every tab shown;
    /// otherwise in its simple one.
    pub advanced_administration: bool,
}
