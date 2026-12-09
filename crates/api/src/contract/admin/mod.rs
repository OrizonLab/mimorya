//! What the administration screens are answered with, and what they write.

mod absences;
mod account_erasure;
mod activity;
mod approval_routing;
mod assignments;
mod audit_chain;
mod audit_export;
mod autonomy;
mod bearer_tokens;
mod connector_catalog;
mod connectors;
mod decisions;
mod domain_proofs;
mod embedding;
mod evaluation_settings;
mod gateways;
mod getting_started;
mod google_workspace;
mod identity_providers;
mod knowledge_shares;
mod llm;
mod mail_server;
mod mcp_oauth;
mod memory_settings;
mod microsoft365;
mod mission_settings;
mod model_escalation;
mod model_presets;
mod model_supply;
mod organization;
mod policies;
mod policy_proposals;
mod processing_register;
mod rest_connectors;
mod rest_import;
mod retention;
mod roles;
mod scim;
mod scim_groups;
mod second_factor_policy;
mod skill_catalog;
mod skill_eval_cases;
mod skill_evaluations;
mod skills;
mod time_saved;
mod users;

pub use absences::{AbsenceRecorded, CollaboratorAbsence};
pub use account_erasure::{AccountErasure, ErasedAccount};
pub use activity::{
    AuditActor, AuditEntry, AuditLog, AuditOutcome, JevPrice, OperatorModelPrice, UsageKind,
    UsageRole, UsageRow, UsageSummary,
};
pub use approval_routing::{ApprovalRoutingUpdate, ApprovalRoutingView};
pub use assignments::{Assignment, AssignmentScope, RoleGrant};
pub use audit_chain::{
    AuditAnchorCheck, AuditAnchorFound, AuditChainBreak, AuditChainCheck, AuditChainPlace,
    AuditChainVerification,
};
pub use audit_export::AuditExportTokens;
pub use autonomy::{AutonomyLevel, AutonomyUpdate, AutonomyView};
pub use bearer_tokens::{BearerTokenCreated, BearerTokenView, NewBearerToken};
pub use connector_catalog::{
    CatalogApplication, CatalogApplicationAuthorization, CatalogApplicationCategory,
    CatalogConnectorAdded, CatalogConnectorAddition, ConnectorCatalog,
};
pub use connectors::{
    ConnectorDetails, ConnectorStatus, ConnectorTest, ConnectorTrial, ConnectorType,
    ConnectorUpdate, ConnectorView, Connectors, DelegablePermission, McpEndpoint, NewConnector,
    TestedTool, ToolPolicy, ToolPolicyChange, risks,
};
pub use decisions::{
    DecisionEngineChoice, DecisionModeChoice, DecisionSettingsUpdate, DecisionSettingsView,
    DecisionTestResult, DecisionUsageKey, DecisionUsageUpdate, DecisionUsageView,
};
pub use domain_proofs::{DomainProofRequest, DomainProofView};
pub use embedding::{
    EmbeddingChoice, EmbeddingKind, EmbeddingSettingsView, EmbeddingTestResult, EmbeddingView,
};
pub use evaluation_settings::{EvaluationSettingsUpdate, EvaluationSettingsView};
pub use gateways::{
    GatewayUpdate, GatewayView, Gateways, NewSlackGateway, NewTeamsGateway, NewTelegramGateway,
};
pub use getting_started::{GettingStarted, GettingStartedItem, GettingStartedStepView};
pub use google_workspace::{GoogleWorkspaceApp, NewGoogleWorkspaceConnector};
pub use identity_providers::{
    IdentityProviderUpdate, IdentityProviderView, IdentityProvidersView, NewIdentityProvider,
};
pub use knowledge_shares::{KnowledgeShareView, KnowledgeShares, NewKnowledgeShare, ShareableUnit};
pub use llm::{LlmChoice, LlmSettingsView, LlmTestResult, LlmView, PlatformModel, ProviderKind};
pub use mail_server::{
    MailImapServer, MailServerView, MailSmtpSecurity, MailSmtpServer, NewMailServerConnector,
};
pub use mcp_oauth::{
    McpOAuth, McpOAuthAuthorization, McpOAuthDeclaration, McpOAuthHolder, OAuthAuthorizationStart,
    OAuthClientAuth,
};
pub use memory_settings::{MemorySettingsUpdate, MemorySettingsView};
pub use microsoft365::{Microsoft365App, NewMicrosoft365Connector};
pub use mission_settings::{MissionSettingsUpdate, MissionSettingsView};
pub use model_escalation::{
    EscalationMechanism, EscalationSpending, MechanismView, ModelEscalationSettings,
    ModelEscalationUpdate, ModelEscalationView, RouterRoute, RouterRoutes,
};
pub use model_presets::{ModelPresetChoice, ModelPresetView, ModelPresetsView};
pub use model_supply::{CreditPayment, ModelSupplyView, SupplyFormulaView, SupplyRunsView};
pub use policies::{
    ConditionAttribute, NewPolicy, PermissionName, Policies, PolicyEffect, PolicyUpdate,
    PolicyView, RestrictablePermission,
};
pub use policy_proposals::{
    NewPolicyProposal, PolicyProposalView, PolicyProposals, ProposalPerson, ProposalStatus,
};
pub use processing_register::{
    ControllerContactView, ProcessingRegisterView, RecipientChoiceView, RecipientPlaceView,
    RegisterActivity, RegisterRecipient,
};
pub use rest_connectors::{
    HttpMethod, NewRestConnector, ParameterLocation, ParameterType, RestApi, RestOperation,
    RestParameter,
};
pub use rest_import::{OpenApiDescription, RestImport};
pub use retention::{
    RetentionDurationView, RetentionKindName, RetentionUnitName, RetentionUpdate, RetentionView,
};
pub use scim::ScimTokens;
pub use scim_groups::{
    GroupRoleGrant, GroupRoleView, ScimGroupMemberView, ScimGroupMembers, ScimGroupView, ScimGroups,
};
pub use second_factor_policy::{
    SecondFactorPolicyUpdate, SecondFactorPolicyView, SecondFactorRequirement,
};

pub use organization::{
    NewOrgUnit, OrgPerson, OrgUnitType, OrgUnitUpdate, OrgUnitView, Organization,
};
pub use roles::{Enforcement, NewRole, PermissionView, RoleUpdate, RoleView, Roles};
pub use skill_catalog::{
    CatalogHeldSkill, CatalogPackView, CatalogSkillView, SkillCatalog, SkillCatalogAddition,
    SkillCatalogUpdate,
};
pub use skill_eval_cases::{SkillEvalCaseInput, SkillEvalCaseView};
pub use skill_evaluations::{
    CaseOutcomeView, CaseResultView, EvaluatedCaseView, EvaluationRequest, EvaluationStatus,
    SkillEvaluationDetail, SkillEvaluationView, SkillEvaluations, ToolCallView,
};
pub use skills::{
    NewSkill, NewSkillVersion, SkillActivation, SkillDetail, SkillList, SkillRejection,
    SkillStatus, SkillUpdate, SkillVersionCreated, SkillVersionStatus, SkillVersionView, SkillView,
};
pub use time_saved::{HourlyCostUpdate, HourlyCostView, SkillTimeSaved};
pub use users::{
    AccountStatus, AccountUpdate, Directory, DirectoryRights, DirectoryUser, InvitationIssued,
    IssuedInvitation, NewAccount, ResetLinkSent, Sensitivity, StatusChange, TemporaryPassword,
    UserCreated,
};
