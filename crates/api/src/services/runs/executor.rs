//! Executes one run in the background: assembles the agent runtime for the
//! user, starts or resumes it. The runtime records the outcome through its
//! ports; a failure or a panic is recorded as a failed run and never reaches
//! the caller. A mission's stage (ADR-089) hands over to the next once its
//! budget is spent, starts with the sources the earlier ones collected, and
//! has its final answer reviewed by a model against the mission's criteria.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use chrono::Utc;
use futures::FutureExt;
use mimorya_agent::decision::{DecisionUsage, RunDecisions};
use mimorya_agent::llm::{Effort, EscalationRoute, LlmMessage, ModelRouter, PriceTable, RunKind};

use mimorya_agent::runtime::{
    AgentRuntime, ApprovalDecisions, AttachedFile, BudgetLimits, EnginePorts, Escalation,
    InterruptedCall, RunCheckpoint, RunConfig, RunEvent, RuntimeDeps, StartInput,
    UnavailableConnectors, VerificationConfig, build_user_turn, with_attachments,
};
use mimorya_core::authz::Actor;
use mimorya_core::autonomy::{AutonomyLevel, AutonomyPolicy};
use mimorya_core::tools::Citation;
use mimorya_db::Database;
use mimorya_db::repositories::missions::mission_evidence;
use mimorya_db::repositories::runs::{RunRow, RunStatus};

use super::approval_notice::ApprovalNotifier;
use super::context::{build_run_tools, recall_memories};
use super::db_ports::{RunScope, engine_ports};
use super::earlier_suspect::earlier_suspect;
use super::escalation_budget::MonthlyBudget;
use super::events::record_run_event;
use super::fence::{LeaseFence, lost};
use super::images::read_images;
use super::lesson_capture::LessonCapture;
use super::outcome::{CRASH_MESSAGE, record_crash};
use super::run_access::RunAccess;
use super::run_kind::run_kind;
use super::start_context::{Starting, start_context};
use super::summaries::ConversationSummaries;
use crate::services::access::{AccessContext, AccessService};
use crate::services::account_links::AccountLinkService;
use crate::services::connectors::ConnectorService;
use crate::services::embeddings::EmbeddingService;
use crate::services::event_bus::RunEventBus;
use crate::services::llm::{DecisionScope, LlmService, Models, SupplyGuard};

const MAX_CORRECTION_ATTEMPTS: u32 = 2;

/// The usages asked as a run starts: the router's choice (D1) and the
/// skills listed (D2).
const AT_START: &[DecisionUsage] = &[DecisionUsage::ModelRouting, DecisionUsage::SkillChoice];

/// What a run's runtime is built for.
struct RunSetup {
    actor: Actor,
    /// As the company's model router tells runs apart (ADR-207).
    kind: RunKind,
    /// Whether a person awaits its first answer.
    patient: bool,
    /// The company's models, taken once for the execution (ADR-208).
    models: Arc<Models>,
    /// The company's decisions, asked as a run starts (ADR-213).
    decisions: Option<Arc<RunDecisions>>,
}

pub struct RunExecutor {
    pub db: Database,
    /// Where each step of a run reads its user's rights again (ADR-035).
    pub access: Arc<AccessService>,
    pub llm: Arc<LlmService>,
    pub prices: Arc<PriceTable>,
    /// Searches each company's memory by meaning too (ADR-074).
    pub embeddings: Arc<EmbeddingService>,
    /// Draws a lesson from each completed run, where chosen (ADR-076).
    pub lessons: LessonCapture,
    /// Folds each conversation's older messages into its summary (ADR-145).
    pub summaries: ConversationSummaries,
    pub connectors: Arc<ConnectorService>,
    /// Where the tools reach the accounts each person linked (ADR-117).
    pub account_links: Arc<AccountLinkService>,
    pub bus: Arc<RunEventBus>,
    /// Tells a manager a request awaits them (ADR-060).
    pub notifier: ApprovalNotifier,
    pub assistant_name: String,
    pub llm_judge: bool,
}

pub enum ExecutionMode {
    Start {
        history: Vec<LlmMessage>,
        text: String,
        /// The files joined to its request (ADR-262).
        files: Vec<AttachedFile>,
    },
    Resume {
        /// The saved checkpoint (`agent_runs.state`), decoded by the executor
        /// so that a corrupt state is recorded as a failed run.
        state: serde_json::Value,
        decisions: ApprovalDecisions,
    },
    /// Taken up again after a stop of the service (ADR-053).
    Recover {
        state: serde_json::Value,
        /// Calls the run started since that checkpoint, or the approved
        /// actions it was running.
        interrupted: Vec<InterruptedCall>,
        /// Shown should the engine not even start: the actions to check.
        crash_message: String,
    },
}

impl RunExecutor {
    /// Executes `run` under `fence`, its lease here: an execution whose
    /// lease went to another executor stops, leaving the run to it (ADR-086).
    pub async fn execute(
        &self,
        access: Arc<AccessContext>,
        run: RunRow,
        mode: ExecutionMode,
        fence: LeaseFence,
    ) {
        let scope = RunScope {
            tenant_id: access.subject.tenant_id,
            run_id: run.id,
            user_id: access.subject.user_id,
            conversation_id: run.conversation_id,
            mission_id: run.mission_id,
        };
        // A run taken up that crashes says which actions to check.
        let message = match &mode {
            ExecutionMode::Recover { crash_message, .. } => crash_message.clone(),
            _ => CRASH_MESSAGE.to_owned(),
        };
        let attempt = AssertUnwindSafe(self.run(&access, &run, scope, mode, &fence));
        let error = match attempt.catch_unwind().await {
            Ok(Ok(())) => return,
            Ok(Err(error)) if lost(&error) => {
                tracing::warn!(run_id = %run.id, "Run's lease lost: left to the executor that took it up");
                return;
            }
            Ok(Err(error)) => format!("{error:#}"),
            Err(_) => "panic".to_string(),
        };
        tracing::error!(run_id = %run.id, error, "Run crashed");
        let status = match record_crash(&self.db, &self.bus, scope, &message, fence.owner()).await {
            Ok(Some(status)) => status,
            // Its end is already announced (the stale-run sweep failed it).
            Ok(None) => return,
            Err(error) => {
                tracing::error!(run_id = %run.id, error = format!("{error:#}"), "Failed to record run failure");
                RunStatus::Failed
            }
        };
        // Clients following the run learn how it ended, whatever the path.
        let finished = RunEvent::RunFinished {
            status: status.as_str().into(),
            error: (status == RunStatus::Failed).then(|| "Erreur interne".into()),
        };
        let (tenant_id, run_id) = (scope.tenant_id, scope.run_id);
        if let Err(error) = record_run_event(&self.db, &self.bus, tenant_id, run_id, finished).await
        {
            tracing::warn!(run_id = %run.id, error = format!("{error:#}"), "Failed to announce run failure");
        }
    }

    async fn run(
        &self,
        access: &AccessContext,
        run: &RunRow,
        scope: RunScope,
        mode: ExecutionMode,
        fence: &LeaseFence,
    ) -> anyhow::Result<()> {
        // The company's models, taken once for this execution: its calls go
        // to them and are charged as they say, whatever changes meanwhile
        // (ADR-208).
        let models = self.llm.resolve(access.subject.tenant_id).await?;
        let ports = &engine_ports(self, scope, fence.clone(), models.clone());
        // A hook's run stays one when it resumes (ADR-109).
        let actor = Actor::agent(Some(run.id)).with_channel(run.channel.clone());
        let kind = run_kind(&self.db, run).await?;
        // A person awaits the first answer of a turn of conversation only:
        // then alone does it go without a connector still starting once its
        // patience is over. Not a resumed run, which does the actions that
        // were validated with every tool it had (ADR-177).
        let starting = matches!(mode, ExecutionMode::Start { .. });
        let patient = starting && kind == RunKind::Conversation;
        // The company's decisions, asked only as a run starts and if it set a
        // usage of them, on this execution's models (ADR-213); a decision
        // never blocks a run: unread, it asks none.
        let decisions = match starting {
            true => self.decisions(access, run, &models).await,
            false => None,
        };
        let setup = RunSetup {
            actor: actor.clone(),
            kind,
            patient,
            models,
            decisions: decisions.clone(),
        };
        let (runtime, unavailable) = self.runtime_for(access, run, ports, fence, setup).await?;
        match mode {
            ExecutionMode::Start {
                mut history,
                text,
                files,
            } => {
                // A mission's later stage asks to go on: its objective says
                // what to recall, and which skills it needs.
                let wanted = if run.mission_id.is_some() {
                    &run.objective
                } else {
                    &text
                };
                let starting = Starting {
                    access,
                    actor: &actor,
                    assistant_name: &self.assistant_name,
                    request: wanted,
                };
                let start =
                    start_context(&self.db, starting, decisions.as_deref(), Utc::now()).await?;
                let memories =
                    recall_memories(&self.db, &self.embeddings, access, &actor, wanted, run.id)
                        .await?;
                let evidence = self.earlier_sources(access, run).await?;
                let earlier_suspect = earlier_suspect(&self.db, run).await?;
                // The files before the words, the images beside them,
                // their bytes read now (ADR-262).
                let (words, mut images) = with_attachments(&text, &files);
                read_images(&self.db, scope.tenant_id, &mut history, &mut images).await?;
                runtime
                    .start(StartInput {
                        system: start.system,
                        history,
                        user_turn: build_user_turn(&words, &memories),
                        user_images: images,
                        unavailable,
                        evidence,
                        decided: start.decided,
                        skills_shown: start.shown,
                        earlier_suspect,
                    })
                    .await?;
            }
            ExecutionMode::Resume { state, decisions } => {
                let mut checkpoint: RunCheckpoint = serde_json::from_value(state)?;
                read_images(&self.db, scope.tenant_id, &mut checkpoint.messages, &mut []).await?;
                runtime.resume(checkpoint, &decisions).await?;
            }
            ExecutionMode::Recover {
                state, interrupted, ..
            } => {
                let mut checkpoint: RunCheckpoint = serde_json::from_value(state)?;
                read_images(&self.db, scope.tenant_id, &mut checkpoint.messages, &mut []).await?;
                runtime.recover(checkpoint, interrupted).await?;
            }
        }
        Ok(())
    }

    /// The company's decisions for a run that starts, if it set a usage of
    /// them; none when they cannot be read (ADR-213).
    async fn decisions(
        &self,
        access: &AccessContext,
        run: &RunRow,
        models: &Arc<Models>,
    ) -> Option<Arc<RunDecisions>> {
        let scope = DecisionScope {
            run_id: Some(run.id),
            user_id: Some(access.subject.user_id),
        };
        let tenant_id = access.subject.tenant_id;
        self.llm
            .run_decisions(tenant_id, scope, models, AT_START)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(error = %error, "Decisions unread: the run asks none");
                None
            })
    }

    /// The sources the earlier stages of the run's mission collected; none
    /// for a run of no mission.
    async fn earlier_sources(
        &self,
        access: &AccessContext,
        run: &RunRow,
    ) -> anyhow::Result<Vec<Citation>> {
        let Some(mission_id) = run.mission_id else {
            return Ok(Vec::new());
        };
        let mut tx = self.db.begin(access.subject.tenant_id).await?;
        let sources = mission_evidence(&mut tx, mission_id).await?;
        tx.commit().await?;
        Ok(match sources {
            Some(sources) => serde_json::from_value(sources)?,
            None => Vec::new(),
        })
    }

    /// The run's runtime, and the connectors in reach of its user that
    /// could not start (told to a run that starts, ADR-048).
    async fn runtime_for(
        &self,
        access: &AccessContext,
        run: &RunRow,
        ports: &EnginePorts,
        fence: &LeaseFence,
        setup: RunSetup,
    ) -> anyhow::Result<(AgentRuntime, UnavailableConnectors)> {
        let RunSetup {
            actor,
            kind,
            patient,
            models,
            decisions,
        } = setup;
        // A run awaiting approval may be resumed after a restart without a
        // provider, or after its company changed or removed its own.
        let Some(provider) = models.runs_provider()? else {
            anyhow::bail!("no model provider configured");
        };
        // Answers reviewed by the model the company chose for it, if any (ADR-108).
        let router = match models.reviewer() {
            Some(reviewer) => ModelRouter::new(provider).with_verification(reviewer),
            None => ModelRouter::new(provider),
        };
        let tools = build_run_tools(access, &actor, ports, &self.connectors, patient).await?;
        let budget: BudgetLimits = serde_json::from_value(run.budget.clone())?;
        let level = AutonomyLevel::parse(&run.autonomy_level)
            .ok_or_else(|| anyhow::anyhow!("unknown autonomy level {}", run.autonomy_level))?;
        let mut deps = RuntimeDeps::new(
            router,
            Arc::new(RunAccess::new(
                self.access.clone(),
                access.subject.tenant_id,
                access.subject.user_id,
                fence.clone(),
            )),
            Arc::new(tools.registry),
            ports.clone(),
            self.prices.clone(),
        );
        // The company's stronger model, if its runs may escalate (ADR-207).
        let tenant_id = access.subject.tenant_id;
        deps.escalation = models.escalation.clone().map(|model| Escalation {
            provider: model.provider,
            after_failure: model.after_failure,
            // The router's rule for this kind of run (step 2).
            router: model.router.then(|| model.routes.of(kind)),
            advisor: model.advisor.clone(),
            max_per_run: model.max_per_run,
            budget: Arc::new(MonthlyBudget::new(
                self.db.clone(),
                tenant_id,
                model.monthly_budget_micros,
            )),
        });
        // Held to the operator's supply of the company before each call
        // (ADR-208), its sub-agents with it.
        deps.supply = Some(Arc::new(SupplyGuard::new(
            self.db.clone(),
            tenant_id,
            Arc::clone(&models),
        )));
        // Asked by the router only where its rule classifies the request
        // (ADR-213, D1).
        let router = deps.escalation.as_ref().and_then(|e| e.router);
        if router == Some(EscalationRoute::Classification) {
            deps.decisions = decisions;
        }
        let runtime = AgentRuntime::new(
            deps,
            RunConfig {
                run_id: run.id,
                actor,
                objective: run.objective.clone(),
                autonomy: AutonomyPolicy::new(level),
                budget,
                success_criteria: run.success_criteria.clone(),
                verification: VerificationConfig {
                    // A mission's answer is reviewed against its criteria.
                    llm_judge: self.llm_judge || run.mission_id.is_some(),
                    // And on the quality criteria of the skills it loads (ADR-106).
                    skill_criteria: true,
                    max_correction_attempts: MAX_CORRECTION_ATTEMPTS,
                },
                effort: Some(Effort::High),
                handoff: run.mission_id.is_some(),
            },
        );
        Ok((runtime, tools.unavailable))
    }
}
