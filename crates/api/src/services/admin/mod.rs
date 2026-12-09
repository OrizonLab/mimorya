//! Workspace administration: accounts and the absence of a collaborator who
//! cannot declare it, organisation, custom roles, role assignments, access
//! policies, skills, their evaluation cases and evaluations, the company's
//! model provider, its identity providers and its conversation gateways.
//! Every operation requires its permission on the whole company, refuses to
//! act on the administrator's own account, runs in one transaction with its
//! audit entry, and refreshes the cached authorization data of the tenant.
//!
//! Changes of one company are serialised (`begin_change`): each one checks
//! its rules on the data as stored, not on the request's cached view, so two
//! administrators acting at once cannot build a cycle in the tree or revoke
//! each other's rights.

mod absence_mail;
mod absences;
mod account_access;
mod account_erasure;
mod added_connectors;
mod approval_routing;
mod assignments;
mod autonomy;
mod connector_authorization;
mod connector_catalog;
mod connector_config;
mod connector_deletion;
mod connector_identity;
mod connector_oauth;
mod connector_oauth_holder;
mod connector_rules;
mod connector_test;
mod connector_trial;
mod connectors;
mod decisions;
mod domain_proofs;
mod embedding;
mod evaluation_settings;
mod gateway_check;
mod gateway_withdrawal;
mod gateways;
mod getting_started;
mod google_workspace;
mod hourly_cost;
mod identity_providers;
mod invitations;
mod knowledge_shares;
mod link_applications;
mod link_sender;
mod llm;
mod mail_server;
mod mcp_config;
mod memory_settings;
mod microsoft365;
mod mission_settings;
mod model_escalation;
mod model_presets;
mod model_supply;
mod oauth_client;
mod oauth_version;
mod org_units;
mod policies;
mod policy_changes;
mod policy_checks;
mod policy_proposals;
mod processing_register;
mod provider_designation;
mod reset_links;
mod rest_connectors;
mod retention;
mod roles;
mod scim_group_roles;
mod second_factor_policy;
mod second_factor_reset;
mod skill_catalog;
mod skill_catalog_updates;
mod skill_eval_cases;
mod skill_evaluations;
mod skill_proposals;
mod skill_time;
mod skills;
mod teams_gateway;
mod telegram_gateway;
mod users;

pub use absences::{AbsenceAdmin, absence_of, declare_absence_for, end_absence_for};
pub(crate) use account_access::{TakenAccess, let_go, take_access};
pub use account_erasure::erase_account;
pub use approval_routing::{manager_risks, set_manager_risks};
pub use assignments::{grant_role, revoke_role};
pub use autonomy::{default_autonomy, set_default_autonomy};
pub use connector_authorization::{
    AUTHORIZATION_COOKIE, AuthorizationFailure, AuthorizationStart, OAuthReturn, PERSON_AUTHORIZED,
    PersonServer, attempt_holder, authorization_cookie, cleared_authorization_cookie,
    finish_authorization, finish_person_authorization, list_person_servers,
    redirect_uri as oauth_redirect_uri, remove_authorization, remove_person_authorization,
    start_authorization, start_person_authorization,
};
pub(crate) use connector_authorization::{revoke_all_waited, take_company_authorizations};
pub use connector_catalog::{
    CatalogAddition, CatalogAdditionInput, OAuthReturnTo, add_catalog_connector, added_from_catalog,
};
pub use connector_config::{Editable, RestChanges};
pub use connector_deletion::delete_connector;
pub use connector_oauth::{OAuthInput, declare_oauth, remove_oauth};
pub use connector_oauth_holder::set_oauth_holder;
pub use connector_rules::ToolPolicyInput;
pub use connector_test::{
    ConnectorTestOutcome, TEST_OWN_AUTHORIZATION, TestedTool, test_connector,
};
pub use connector_trial::{McpTrial, TrialServices, try_mcp_connector};
pub use connectors::{
    ConnectorAdmin, ConnectorChanges, NewMcpConnector, TokenChange, create_mcp_connector,
    update_connector,
};
pub use decisions::{
    DEFAULT_THRESHOLD, DecisionTested, DecisionsOverview, company_decisions,
    reset_company_decisions, set_company_decisions, test_company_decisions,
};
pub use domain_proofs::prove_domain;
pub use embedding::{
    EmbeddingInput, EmbeddingTestOutcome, configure_embedding, reset_embedding, test_embedding,
};
pub use evaluation_settings::{
    company_evaluation_spending, reset_company_evaluation_limit, set_company_evaluation_limit,
};
pub use gateway_check::check_gateway;
pub(crate) use gateway_withdrawal::withdraw_gateway;
pub use gateways::{
    GatewayChanges, NewSlackGatewayInput, change_gateway, declare_slack_gateway, remove_gateway,
};
pub use getting_started::getting_started;
pub use google_workspace::{NewGoogleWorkspace, create_google_workspace_connector};
pub(crate) use hourly_cost::company_hourly_cost;
pub use hourly_cost::{hourly_cost, set_hourly_cost};
pub use identity_providers::{
    ProviderChanges, ProviderDeclaration, change_identity_provider, declare_identity_provider,
    remove_identity_provider,
};
pub use invitations::{IssuedInvitation, issue_invitation};
pub use knowledge_shares::{remove_knowledge_share, share_knowledge};
pub use link_sender::LinkSender;
pub use llm::{LlmInput, LlmTestOutcome, configure_llm, reset_llm, test_llm};
pub use mail_server::{MailChanges, NewMailServer, create_mail_server_connector};
pub use mcp_config::oauth_unreadable;
pub use memory_settings::{lesson_capture, set_lesson_capture};
pub use microsoft365::{NewMicrosoft365, create_microsoft365_connector};
pub use mission_settings::{
    company_mission_limits, reset_company_mission_limits, set_company_mission_limits,
};
pub use model_escalation::{
    EscalationOverview, StoredEscalation, company_model_escalation, escalation_budget,
    reset_company_model_escalation, set_company_model_escalation,
};
pub use model_presets::{
    CONFIRMATION_CHANGED, CONFIRMATION_NEEDED, NO_KEY_ON_SUPPLY, apply_model_preset,
    company_model_presets,
};
pub use model_supply::{RunsOn, SupplyOverview, company_model_supply};
pub use oauth_version::OAuthSeen;
pub use org_units::{NewUnitInput, UnitChanges, create_unit, delete_unit, update_unit};
pub use policies::{PolicyChanges, PolicyInput, create_policy, delete_policy, update_policy};
pub use policy_proposals::{
    ProposalInput, approve_policy_proposal, propose_policy, reject_policy_proposal,
    withdraw_policy_proposal,
};
pub(crate) use processing_register::register_facts;
pub use processing_register::{RegisterSources, processing_register};
pub use reset_links::send_reset_link;
pub use rest_connectors::{NewRestConnector, create_rest_connector, read_openapi};
pub use retention::{
    CompanyRetention, DURATIONS_CHANGED, RetentionDuration, company_retention,
    set_company_retention,
};
pub use roles::{RoleChanges, RoleInput, create_role, delete_role, update_role};
pub(crate) use scim_group_roles::held_company_wide;
pub use scim_group_roles::{associate_group_role, dissociate_group_role};
pub use second_factor_policy::{company_second_factor_policy, set_company_second_factor_policy};
pub use second_factor_reset::reset_second_factor;
pub use skill_catalog::add_catalog_skill;
pub use skill_catalog_updates::prepare_catalog_version;
pub use skill_eval_cases::{EvalCaseInput, change_eval_case, create_eval_case, remove_eval_case};
pub use skill_evaluations::launch_evaluation;
pub use skill_proposals::reject_skill_proposal;
pub use skill_time::set_skill_time;
pub use skills::{
    SkillInput, VersionInput, activate_skill, add_skill_version, create_skill, delete_skill,
    retire_skill, update_skill,
};
pub use teams_gateway::{NewTeamsGatewayInput, declare_teams_gateway};
pub use telegram_gateway::{NewTelegramGatewayInput, declare_telegram_gateway};
pub(crate) use users::grant_member_role;
pub use users::{NewUserInput, UserChanges, create_user, reset_password, update_user};

use mimorya_core::DomainError;
use mimorya_core::authz::{Actor, AuthorizationEngine, DataScope, OrgTree};
use mimorya_db::repositories::administrators::{Recipient, possible_administrators};
use mimorya_db::repositories::audit::AuditEntry;
use mimorya_db::repositories::org::{
    AuthorizationData, load_authorization_data, load_org_units, load_user_access,
};
use mimorya_db::{Database, TenantTx};
use uuid::Uuid;

use crate::services::AccessContext;

/// Opens the transaction of a change under the company's administration lock,
/// once the administrator still holds `permission` company-wide on the stored
/// data: their account and assignments, and the roles and policies themselves
/// (another administrator may have revoked, disabled or narrowed them
/// meanwhile; the request's cached view would not show it).
async fn begin_change(
    db: &Database,
    access: &AccessContext,
    permission: &str,
) -> anyhow::Result<TenantTx> {
    Ok(begin_checked_change(db, access, permission).await?.0)
}

/// `begin_change`, with the engine of the stored rules it checked the
/// administrator on: what checks another account's rights in the same
/// change (`holds_company_wide`).
async fn begin_checked_change(
    db: &Database,
    access: &AccessContext,
    permission: &str,
) -> anyhow::Result<(TenantTx, AuthorizationEngine)> {
    let mut tx = db.begin(access.subject.tenant_id).await?;
    tx.lock_administration().await?;
    let engine = engine_of(load_authorization_data(&mut tx).await?)?;
    if !holds_company_wide(&mut tx, &engine, access.subject.user_id, permission).await? {
        return Err(DomainError::forbidden(format!(
            "Permission requise sur toute l’entreprise : {permission}"
        ))
        .into());
    }
    Ok((tx, engine))
}

/// The engine of the company's rules as stored: its units, roles and
/// policies.
pub(crate) fn engine_of(data: AuthorizationData) -> anyhow::Result<AuthorizationEngine> {
    let definitions = data.roles.into_iter().map(|r| r.definition).collect();
    Ok(
        AuthorizationEngine::new(OrgTree::new(data.units)?, definitions, data.policies)
            .with_knowledge_shares(data.knowledge_shares),
    )
}

/// Whether `user_id` holds `permission` on the whole company as the stored
/// data say now: an active account, its assignments, and `engine`'s rules,
/// deny policies included. What an administration change requires
/// (`begin_change`), and what tells apart the administrators told of what
/// awaits their decision (`company_wide_administrators`).
pub(crate) async fn holds_company_wide(
    tx: &mut TenantTx,
    engine: &AuthorizationEngine,
    user_id: Uuid,
    permission: &str,
) -> anyhow::Result<bool> {
    let current = load_user_access(tx, user_id).await?;
    Ok(current
        .filter(|a| a.profile.status == "active")
        .is_some_and(|a| {
            engine.data_scope(&a.subject, permission, &Actor::user()) == DataScope::All
        }))
}

/// The company's accounts holding `permission` on the whole company as the
/// stored data say now (`holds_company_wide`), by name: who is told of what
/// awaits an administrator's decision (ADR-102, ADR-170). Not an
/// administrator of a unit only, nor a disabled account, nor a role whose
/// assignment expired, nor someone a deny policy keeps from it.
pub(crate) async fn company_wide_administrators(
    tx: &mut TenantTx,
    engine: &AuthorizationEngine,
    permission: &str,
) -> anyhow::Result<Vec<Recipient>> {
    let mut administrators = Vec::new();
    for candidate in possible_administrators(tx, permission).await? {
        if holds_company_wide(tx, engine, candidate.user_id, permission).await? {
            administrators.push(candidate);
        }
    }
    Ok(administrators)
}

/// The organisation tree as stored now (read under the administration lock).
async fn current_tree(tx: &mut TenantTx) -> anyhow::Result<OrgTree> {
    Ok(OrgTree::new(load_org_units(tx).await?)?)
}

fn audit_entry(
    access: &AccessContext,
    action: &str,
    resource_type: &str,
    resource_id: Uuid,
) -> AuditEntry {
    AuditEntry::new(access.subject.tenant_id, "user", action, "success")
        .by_user(access.subject.user_id)
        .resource(resource_type, resource_id)
}

/// Administrators do not change their own account, rights or status: it
/// takes another administrator (no self-escalation, no self-lockout).
fn refuse_self(access: &AccessContext, user_id: Uuid) -> Result<(), DomainError> {
    if access.subject.user_id == user_id {
        return Err(DomainError::forbidden(
            "Vous ne pouvez pas modifier votre propre compte ni vos propres habilitations depuis l’administration",
        ));
    }
    Ok(())
}
