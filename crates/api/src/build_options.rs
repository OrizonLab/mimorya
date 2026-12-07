//! What a test changes of the server it builds (`build_app`): the model,
//! the mailer, the networks and services it reaches. A production start
//! leaves every option to its default.

use std::net::SocketAddr;
use std::sync::Arc;

use mimorya_agent::llm::{LlmProvider, PriceTable};
use mimorya_connectors::catalog::CatalogConnector;
use mimorya_connectors::outbound::{NetworkPolicy, TrustedRoot};

use crate::mail::Mailer;
use crate::services::runs::LeaseTiming;
use crate::services::sso::TxtLookup;
use crate::services::{EmbeddingFactory, ProviderFactory};

#[derive(Default)]
pub struct BuildOptions {
    /// Replaces the provider built from configuration (tests); `Some(None)`
    /// runs the server without any provider.
    pub provider: Option<Option<Arc<dyn LlmProvider>>>,
    /// Replaces how a company's own provider is built (tests).
    pub provider_factory: Option<ProviderFactory>,
    /// Replaces how a company's embedding model is built (tests).
    pub embedding_factory: Option<EmbeddingFactory>,
    /// Leaves memories to be indexed on demand (`index_pending`), not in the
    /// background (tests that count what a pass embeds).
    pub manual_indexing: bool,
    /// Leaves deposited documents to be classified on demand
    /// (`classify_pending`), not in the background (tests that set what the
    /// decision answers, ADR-213).
    pub manual_document_labels: bool,
    /// Replaces how long a run's lease lasts and how often leases are renewed
    /// and taken up (tests).
    pub run_leases: Option<LeaseTiming>,
    /// Leaves scheduled tasks to be fired on demand (`fire_due_tasks`), not
    /// every minute once interrupted runs are taken up (tests that set when
    /// one is due).
    pub manual_scheduling: bool,
    /// Leaves the answers in Slack to be written on demand
    /// (`reply_to_finished_runs`), not every few seconds (tests that count
    /// them, ADR-127).
    pub manual_gateway_replies: bool,
    /// Replaces the mailer built from configuration (tests); `Some(None)`
    /// sends nothing.
    pub mailer: Option<Option<Arc<dyn Mailer>>>,
    /// Replaces the network the identity providers are reached on, the
    /// connectors' otherwise (end-to-end tests: a local provider, while
    /// connectors keep to the public network but for
    /// `connector_test_servers`).
    pub sso_network: Option<NetworkPolicy>,
    /// Replaces the limit of requests per minute and address (end-to-end
    /// tests: every request comes through the one web relay).
    pub global_rate_limit_per_minute: Option<u32>,
    /// Replaces the system's DNS, where a domain's proof is read (tests).
    pub dns: Option<Arc<dyn TxtLookup>>,
    /// Replaces the issuer a company's Microsoft 365 or Google Workspace
    /// application sends its people to, its directory's at Microsoft or
    /// Google's, as stored (end-to-end tests: the local provider, ADR-118).
    pub account_link_issuer: Option<String>,
    /// Replaces Slack's Web API, which the companies' gateways reach (tests:
    /// a local one, ADR-125).
    pub slack_api: Option<String>,
    /// Replaces TypeSafe's API, which Jev is asked at (tests, ADR-213).
    pub typesafe_api: Option<String>,
    /// Replaces Telegram's Bot API, which the companies' bots reach (tests:
    /// a local one, ADR-133).
    pub telegram_api: Option<String>,
    /// Replaces Microsoft as the companies' Teams bots reach it: Entra, the
    /// Bot Framework's keys and the Teams services they write to (tests: a
    /// local one, ADR-138).
    pub teams_api: Option<String>,
    /// Replaces the prices of the models (tests that count what calls cost:
    /// the scripted model has none of its own).
    pub prices: Option<PriceTable>,
    /// Local servers the connectors reach all the same, by their exact
    /// address and port (end-to-end tests: the MCP servers protected by
    /// OAuth and their authorization servers, ADR-171, and the simulated
    /// IMAP, SMTP and CalDAV servers of the standard mail, ADR-205), while
    /// every other private address stays refused.
    pub connector_test_servers: Vec<SocketAddr>,
    /// The roots the certificates of the tests' simulated mail servers chain
    /// to, trusted beside the webpki roots (ADR-205): set by tests alone,
    /// never read from the environment.
    pub connector_test_roots: Vec<TrustedRoot>,
    /// Applications added to the catalogue of connectors after the
    /// platform's, for the tests' simulated servers (ADR-248): set by tests
    /// alone, never read from the environment.
    pub connector_catalog: Vec<CatalogConnector>,
}
