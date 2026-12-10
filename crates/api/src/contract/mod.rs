//! The API contract: the JSON the routes accept and answer with, as typed
//! structures. The web client's types are generated from them
//! (`apps/web/lib/api/contract.ts`, ADR-036), so that both change together.
//! A request body is strict: an unknown field is refused, not ignored.

mod account_links;
mod account_mail;
pub mod admin;
mod approval_delegation;
mod approvals;
mod attachments;
mod audit_export;
mod brand;
mod common;
mod conversations;
mod document_labels;
mod documents;
mod errors;
mod gateways;
mod health;
mod inbound_hooks;
mod interface;
mod links;
mod memory;
mod missions;
mod notifications;
mod person_authorizations;
mod personal_export;
mod run_stream;
mod runs;
mod scheduled_tasks;
mod scim;
mod scim_body;
mod scim_group;
mod second_factor;
mod session;
mod sso;
mod stored;
mod time_saved;
mod typescript;
mod value_report;
mod welcome;

pub use account_links::{AccountLinkStart, AccountLinkView, AccountLinks, LinkedAccount};
pub use account_mail::{AccountMail, LinkedMailAccount, MailAccountLink, MailAccountView};
pub use approval_delegation::{Absence, ApprovalDelegations, Delegation};
pub use approvals::{Approval, ApprovalDecided, ApprovalList, ApprovalPerson, ApprovalVerdict};
pub use attachments::{AttachmentJoined, AttachmentUpload, MessageAttachment};
pub use audit_export::{AuditExport, ExportedAuditEntry};
pub use brand::{BrandImageView, BrandPalette, BrandView};
pub use common::{Created, Done};
pub use conversations::{
    Citation, ConversationChanges, ConversationCreated, ConversationDetail, ConversationList,
    ConversationSummary, HistorySummary, Message, MessageAccepted, MessageMetadata, MessageRole,
    MissionPart, NewConversation, NewMessage,
};
pub use document_labels::{
    DocumentLabelProposal, DocumentLabelsUpdate, DocumentProposalDismissal, DocumentType,
};
pub use documents::{
    DocumentCreated, DocumentItem, DocumentKind, DocumentList, DocumentQuota, DocumentReplaced,
    DocumentReplacement, DocumentScope, DocumentSpaceOption, DocumentUpload,
};
pub use errors::{ErrorBody, ErrorDetail, ErrorKind};
pub use gateways::{
    AccountGatewayView, AccountGateways, GatewayIdentity, GatewayLinkCode, GatewayLinkPending,
    GatewayLinkPreview, TelegramLink,
};
pub use health::Health;
pub use inbound_hooks::{
    DeliveryOutcome, InboundHook, InboundHookList, InboundHookToken, InboundHookUpdate,
    LastDelivery, NewInboundHook, hook_path, hook_url,
};
pub use interface::{InterfaceChange, InterfaceSettings};
pub use links::{InvitationDetails, LinkPassword, LinkToken, ResetDetails, ResetLinkRequest};
pub use memory::{
    ManualMemory, ManualMemoryKind, MemoryItem, MemoryKind, MemoryList, MemoryReview, MemoryScope,
    MemorySource, MemorySpace, MemoryStatus, ReviewDecision,
};
pub use missions::{Mission, MissionList, MissionStatus, NewMission};
pub use notifications::{NotificationChoices, NotificationSettings};
pub use person_authorizations::{
    PersonAuthorizationState, PersonAuthorizationView, PersonAuthorizations,
};
pub use personal_export::{
    AccountRows, ConversationRows, ExportAccount, PersonalExport, conversation_exports, run_exports,
};
pub use run_stream::{
    ApprovalRequestedEvent, ApprovalResolvedEvent, AssistantDelta, AssistantMessage,
    ConnectorsUnavailable, RunFinished, RunQueued, RunResumed, RunStarted, RunStreamEvent,
    ToolCallEvent, ToolDecision, ToolResultEvent, ToolRisk, UsageEvent, VerificationEvent,
};
pub use runs::{
    AgentProfile, RunBudget, RunDetail, RunEventRecord, RunList, RunListItem, RunRef, RunStatus,
    RunUsage, RunView, ToolInvocation, Verification,
};
pub use scheduled_tasks::{
    LastOccurrence, NewScheduledTask, OccurrenceOutcome, ScheduledTask, ScheduledTaskList,
    ScheduledTaskUpdate,
};
pub use scim::{
    ERROR_SCHEMA as SCIM_ERROR_SCHEMA, LIST_SCHEMA as SCIM_LIST_SCHEMA,
    MAX_RESULTS as SCIM_MAX_RESULTS, ScimErrorBody, ScimServiceProviderConfig, ScimUser,
    ScimUserList, scim_url,
};
pub use scim_body::{
    read_group_fields as scim_group_fields, read_operations as scim_operations,
    read_user_fields as scim_user_fields,
};
pub use scim_group::{ScimGroup, ScimGroupList, ScimMember};
pub use second_factor::{
    RecoveryCodes, SecondFactorCodeInput, SecondFactorEnrolment, SecondFactorEnrolmentRequest,
    SecondFactorStatus, SignIn, SignInNext,
};
pub use session::{
    AssistantStatus, AuthOptions, Credentials, Me, MeTenant, MeUser, OrgUnitRef, PasswordUpdate,
};
pub use sso::{SsoDiscovery, SsoLink, SsoLinkLookup, SsoLookup, SsoProvider, SsoStart};
pub use time_saved::{RequestFeedback, TimeSavedInput};
pub use value_report::{
    ReportPeriodView, ReportQuery, SeriesGranularityView, ValueFigures, ValuePoint, ValueReport,
    ValueSkill, ValueUnit,
};
pub use welcome::{Welcome, WelcomeSuggestion};

pub(crate) use stored::stored_text;
use typescript::Declarations;

/// The TypeScript module of the contract: every response and request body,
/// with the types they refer to.
pub fn typescript() -> String {
    let mut declarations = Declarations::new();
    declarations.add::<Me>();
    declarations.add::<AuthOptions>();
    declarations.add::<SsoDiscovery>();
    declarations.add::<SsoLink>();
    declarations.add::<SsoStart>();
    declarations.add::<Done>();
    declarations.add::<SignIn>();
    declarations.add::<SecondFactorStatus>();
    declarations.add::<SecondFactorEnrolment>();
    declarations.add::<RecoveryCodes>();
    declarations.add::<PersonalExport>();
    declarations.add::<AccountLinks>();
    declarations.add::<AccountLinkStart>();
    declarations.add::<AccountMail>();
    declarations.add::<NotificationChoices>();
    declarations.add::<PersonAuthorizations>();
    declarations.add::<AccountGateways>();
    declarations.add::<GatewayLinkPreview>();
    declarations.add::<TelegramLink>();
    declarations.add::<Welcome>();
    declarations.add::<ValueReport>();
    declarations.add::<ConversationList>();
    declarations.add::<ConversationCreated>();
    declarations.add::<ConversationDetail>();
    declarations.add::<MessageAccepted>();
    declarations.add::<RequestFeedback>();
    declarations.add::<RunList>();
    declarations.add::<RunDetail>();
    declarations.add::<ApprovalList>();
    declarations.add::<ApprovalDecided>();
    declarations.add::<ApprovalDelegations>();
    declarations.add::<RunStreamEvent>();
    declarations.add::<MemoryList>();
    declarations.add::<ScheduledTaskList>();
    declarations.add::<InboundHookList>();
    declarations.add::<InboundHookToken>();
    declarations.add::<MissionList>();
    declarations.add::<DocumentList>();
    declarations.add::<DocumentItem>();
    declarations.add::<DocumentCreated>();
    declarations.add::<AttachmentJoined>();
    declarations.add::<DocumentReplaced>();
    declarations.add::<Mission>();
    declarations.add::<Created>();
    declarations.add::<InvitationDetails>();
    declarations.add::<ResetDetails>();
    declarations.add::<Health>();
    declarations.add::<BrandView>();
    declarations.add::<admin::Organization>();
    declarations.add::<admin::Directory>();
    declarations.add::<admin::UserCreated>();
    declarations.add::<admin::InvitationIssued>();
    declarations.add::<admin::TemporaryPassword>();
    declarations.add::<admin::ErasedAccount>();
    declarations.add::<admin::ResetLinkSent>();
    declarations.add::<admin::CollaboratorAbsence>();
    declarations.add::<admin::AbsenceRecorded>();
    declarations.add::<admin::Roles>();
    declarations.add::<admin::SkillList>();
    declarations.add::<admin::SkillDetail>();
    declarations.add::<admin::SkillCatalog>();
    declarations.add::<admin::ConnectorCatalog>();
    declarations.add::<admin::CatalogConnectorAdded>();
    declarations.add::<admin::SkillVersionCreated>();
    declarations.add::<admin::SkillEvaluations>();
    declarations.add::<admin::SkillEvaluationDetail>();
    declarations.add::<admin::Policies>();
    declarations.add::<admin::PolicyProposals>();
    declarations.add::<admin::KnowledgeShares>();
    declarations.add::<admin::ApprovalRoutingView>();
    declarations.add::<admin::AutonomyView>();
    declarations.add::<admin::HourlyCostView>();
    declarations.add::<admin::LlmView>();
    declarations.add::<admin::LlmTestResult>();
    declarations.add::<admin::EmbeddingView>();
    declarations.add::<admin::EmbeddingTestResult>();
    declarations.add::<admin::MemorySettingsView>();
    declarations.add::<admin::MissionSettingsView>();
    declarations.add::<admin::EvaluationSettingsView>();
    declarations.add::<admin::ModelEscalationView>();
    declarations.add::<admin::ModelPresetsView>();
    declarations.add::<admin::ModelSupplyView>();
    declarations.add::<admin::GettingStarted>();
    declarations.add::<admin::DecisionSettingsView>();
    declarations.add::<admin::DecisionTestResult>();
    declarations.add::<admin::RetentionView>();
    declarations.add::<admin::ProcessingRegisterView>();
    declarations.add::<admin::SecondFactorPolicyView>();
    declarations.add::<admin::IdentityProvidersView>();
    declarations.add::<admin::Connectors>();
    declarations.add::<admin::Gateways>();
    // Named by `ConnectorView.toolPolicies`, which holds the stored value.
    declarations.add::<admin::ToolPolicy>();
    declarations.add::<admin::ConnectorTest>();
    declarations.add::<admin::McpOAuth>();
    declarations.add::<admin::OAuthAuthorizationStart>();
    declarations.add::<admin::RestImport>();
    declarations.add::<admin::AuditLog>();
    declarations.add::<admin::AuditChainVerification>();
    declarations.add::<admin::AuditExportTokens>();
    declarations.add::<admin::BearerTokenCreated>();
    declarations.add::<admin::ScimTokens>();
    declarations.add::<admin::ScimGroups>();
    declarations.add::<admin::ScimGroupMembers>();
    declarations.add::<AuditExport>();
    declarations.add::<ScimUser>();
    declarations.add::<ScimUserList>();
    declarations.add::<ScimGroup>();
    declarations.add::<ScimGroupList>();
    declarations.add::<ScimErrorBody>();
    declarations.add::<ScimServiceProviderConfig>();
    declarations.add::<admin::UsageSummary>();
    declarations.add::<ErrorBody>();
    macro_rules! declare {
        ($($body:ty),* $(,)?) => { $(declarations.add::<$body>();)* };
    }
    request_bodies!(declare);
    declarations.render()
}

/// Every request body (ADR-039, ADR-040), for `typescript()` and for the test that
/// each one refuses an unknown field: `$apply!(Type, …)`.
macro_rules! request_bodies {
    ($apply:ident) => {
        $apply!(
            Credentials,
            MailAccountLink,
            SsoLookup,
            SsoLinkLookup,
            PasswordUpdate,
            SecondFactorEnrolmentRequest,
            SecondFactorCodeInput,
            NotificationSettings,
            InterfaceChange,
            GatewayLinkCode,
            ResetLinkRequest,
            LinkToken,
            LinkPassword,
            NewConversation,
            ConversationChanges,
            NewMessage,
            TimeSavedInput,
            ApprovalVerdict,
            Absence,
            NewScheduledTask,
            ScheduledTaskUpdate,
            NewInboundHook,
            InboundHookUpdate,
            NewMission,
            ManualMemory,
            MemoryReview,
            DocumentUpload,
            AttachmentUpload,
            DocumentLabelsUpdate,
            DocumentProposalDismissal,
            DocumentReplacement,
            admin::NewAccount,
            admin::AccountUpdate,
            admin::AccountErasure,
            admin::RoleGrant,
            admin::GroupRoleGrant,
            admin::NewOrgUnit,
            admin::OrgUnitUpdate,
            admin::NewRole,
            admin::RoleUpdate,
            admin::NewPolicy,
            admin::PolicyUpdate,
            admin::NewPolicyProposal,
            admin::NewKnowledgeShare,
            admin::NewSkill,
            admin::SkillUpdate,
            admin::SkillTimeSaved,
            admin::NewSkillVersion,
            admin::SkillActivation,
            admin::SkillRejection,
            admin::SkillCatalogAddition,
            admin::SkillCatalogUpdate,
            admin::SkillEvalCaseInput,
            admin::EvaluationRequest,
            admin::NewConnector,
            admin::CatalogConnectorAddition,
            admin::NewRestConnector,
            admin::NewMicrosoft365Connector,
            admin::NewGoogleWorkspaceConnector,
            admin::NewMailServerConnector,
            admin::NewSlackGateway,
            admin::NewTeamsGateway,
            admin::NewTelegramGateway,
            admin::GatewayUpdate,
            admin::OpenApiDescription,
            admin::ConnectorTrial,
            admin::ConnectorUpdate,
            admin::McpOAuthDeclaration,
            admin::McpOAuthHolder,
            admin::LlmChoice,
            admin::EmbeddingChoice,
            admin::MemorySettingsUpdate,
            admin::MissionSettingsUpdate,
            admin::EvaluationSettingsUpdate,
            admin::ModelEscalationUpdate,
            admin::ModelPresetChoice,
            admin::DecisionSettingsUpdate,
            admin::RetentionUpdate,
            admin::SecondFactorPolicyUpdate,
            admin::NewIdentityProvider,
            admin::IdentityProviderUpdate,
            admin::DomainProofRequest,
            admin::ApprovalRoutingUpdate,
            admin::AutonomyUpdate,
            admin::HourlyCostUpdate,
            admin::AuditChainCheck,
            admin::NewBearerToken
        )
    };
}
use request_bodies;

#[cfg(test)]
mod tests;
