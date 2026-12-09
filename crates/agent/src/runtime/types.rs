//! Public types of the agent runtime: dependencies, run configuration and outcomes.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use mimorya_core::authz::Actor;
use mimorya_core::autonomy::AutonomyPolicy;
use uuid::Uuid;

use super::budget::BudgetLimits;
use super::escalation::Escalation;
use super::joined_screen::JoinedScreen;
use super::ports::{AccessSource, EnginePorts, SkillSummary};
use super::state::{EarlierSuspect, PendingApproval, RunCheckpoint};
use super::supply::SupplyLimit;
use super::verification::VerificationReport;
use mimorya_core::tools::Citation;

use super::unavailable::UnavailableConnectors;
use crate::decision::{Counted, RunDecisions};
use crate::llm::{Effort, LlmImage, LlmMessage, ModelRouter, PriceTable};
use crate::tools::ToolRegistry;

#[derive(Clone)]
pub struct RuntimeDeps {
    pub router: ModelRouter,
    /// The user's rights, read again before each step.
    pub access: Arc<dyn AccessSource>,
    pub registry: Arc<ToolRegistry>,
    pub ports: EnginePorts,
    pub prices: Arc<PriceTable>,
    /// Retries of retryable provider errors.
    pub max_provider_retries: u32,
    pub retry_delay: Duration,
    pub tool_timeout: Duration,
    /// The company's model escalation, if its runs have one (ADR-207).
    pub escalation: Option<Escalation>,
    /// What the operator's supply of the company still allows, read before
    /// each call to the model (ADR-208); none, no limit.
    pub supply: Option<Arc<dyn SupplyLimit>>,
    /// The company's decisions, when a usage of them is set (ADR-213).
    pub decisions: Option<Arc<RunDecisions>>,
}

/// How long a tool call may take before the executor stops it: past a
/// connector's own call delay and what it may take to leave its server
/// once the answer is known (`mail_send`, ADR-205).
pub const DEFAULT_TOOL_TIMEOUT: Duration = Duration::from_secs(30);

impl RuntimeDeps {
    pub fn new(
        router: ModelRouter,
        access: Arc<dyn AccessSource>,
        registry: Arc<ToolRegistry>,
        ports: EnginePorts,
        prices: Arc<PriceTable>,
    ) -> Self {
        Self {
            router,
            access,
            registry,
            ports,
            prices,
            max_provider_retries: 2,
            retry_delay: Duration::from_secs(1),
            tool_timeout: DEFAULT_TOOL_TIMEOUT,
            escalation: None,
            supply: None,
            decisions: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerificationConfig {
    /// Model-based review of answers against explicit success criteria.
    pub llm_judge: bool,
    /// Whether the quality criteria of the skills the agent loads review its
    /// answer, by a model (ADR-106): a person's answer, not a sub-agent's
    /// summary.
    pub skill_criteria: bool,
    pub max_correction_attempts: u32,
}

#[derive(Debug, Clone)]
pub struct RunConfig {
    pub run_id: Uuid,
    pub actor: Actor,
    pub objective: String,
    pub autonomy: AutonomyPolicy,
    pub budget: BudgetLimits,
    pub success_criteria: Vec<String>,
    pub verification: VerificationConfig,
    pub effort: Option<Effort>,
    /// A stage of a mission (ADR-089): its budget spent, the run ends with a
    /// progress note for the next stage instead of failing.
    pub handoff: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalDecision {
    pub approved: bool,
    pub comment: Option<String>,
    /// The request expired before anyone decided: not approved, nor refused
    /// by the user.
    pub expired: bool,
}

impl ApprovalDecision {
    pub fn approved() -> Self {
        Self {
            approved: true,
            comment: None,
            expired: false,
        }
    }

    pub fn rejected(comment: Option<String>) -> Self {
        Self {
            approved: false,
            comment,
            expired: false,
        }
    }

    pub fn expired() -> Self {
        Self {
            approved: false,
            comment: None,
            expired: true,
        }
    }
}

pub type ApprovalDecisions = HashMap<Uuid, ApprovalDecision>;

#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    Completed {
        answer: String,
        verification: VerificationReport,
        checkpoint: RunCheckpoint,
    },
    AwaitingApproval {
        approvals: Vec<PendingApproval>,
        checkpoint: RunCheckpoint,
    },
    Failed {
        error: String,
        checkpoint: RunCheckpoint,
    },
    /// A mission's stage that spent its budget, ending with the progress
    /// note the next stage starts from (ADR-089).
    Handoff {
        note: String,
        checkpoint: RunCheckpoint,
    },
}

impl RunOutcome {
    /// `completed` (a stage handed over included), `awaiting_approval` or
    /// `failed`.
    pub fn status(&self) -> &'static str {
        match self {
            Self::Completed { .. } | Self::Handoff { .. } => "completed",
            Self::AwaitingApproval { .. } => "awaiting_approval",
            Self::Failed { .. } => "failed",
        }
    }

    pub fn checkpoint(&self) -> &RunCheckpoint {
        match self {
            Self::Completed { checkpoint, .. }
            | Self::AwaitingApproval { checkpoint, .. }
            | Self::Failed { checkpoint, .. }
            | Self::Handoff { checkpoint, .. } => checkpoint,
        }
    }
}

/// What a run starts with.
pub struct StartInput {
    pub system: String,
    /// Previous turns of the conversation (text only).
    pub history: Vec<LlmMessage>,
    pub user_turn: String,
    /// The images the person joined to the request (ADR-262).
    pub user_images: Vec<LlmImage>,
    /// Connectors in reach of the user that could not start (ADR-048).
    pub unavailable: UnavailableConnectors,
    /// Sources a mission's earlier stages collected (ADR-089): an answer
    /// may cite them.
    pub evidence: Vec<Citation>,
    /// What the decisions made for its start cost (ADR-213, D2), counted in
    /// the run as its own calls.
    pub decided: Vec<Counted>,
    /// The skills the company's decision chose to list before the request
    /// (ADR-213, D2), kept for its sub-agents; none when the system prompt
    /// lists them.
    pub skills_shown: Vec<SkillSummary>,
    /// Where an earlier run of its conversation read a suspect external
    /// content, if one did (ADR-257): it starts held suspect.
    pub earlier_suspect: Option<EarlierSuspect>,
    /// What the company's detection said of the documents joined to the
    /// request (ADR-262; ADR-213, D6): said suspect or unread, the run
    /// starts held suspect; its cost counted in the run.
    pub joined: JoinedScreen,
}
