//! Connectors: each one brings tools that filter their data with the caller's
//! bound authorization. The demo connector serves FICTIONAL data; MCP
//! servers and REST APIs are those a company connects itself (`outbound`);
//! Microsoft 365 and Google Workspace reach each person's own mailbox with
//! the access they granted (`microsoft365`, `google_workspace`); a
//! company's own mail servers are reached with each person's account over
//! IMAP and SMTP (`standard_mail`, ADR-205). Slack,
//! Telegram and Microsoft Teams are reached by a company's gateway, not by
//! tools (`slack`, ADR-125, `telegram`, ADR-133, `teams`, ADR-138).

pub mod catalog;
pub(crate) mod delegated;
pub mod demo_interventions;
pub mod google_workspace;
pub mod mcp;
pub mod microsoft365;
pub mod outbound;
pub mod registry;
pub mod rest;
pub mod slack;
pub mod standard_mail;
pub mod teams;
pub mod telegram;
#[cfg(feature = "testing")]
pub mod testing;
pub mod types;

pub use registry::{connector_type, connector_types};
pub use types::{
    Connector, ConnectorCloser, ConnectorInfo, ConnectorRuntime, DEFAULT_CALL_TIMEOUT,
    DEFAULT_START_TIMEOUT, InstanceContext,
};
