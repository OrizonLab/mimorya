//! Administration endpoints, each reserved to its permission. Reading the
//! directory and the organisation is open to members; managing them, and the
//! company-wide screens, require the permission on the whole company. A
//! refused change is audited with its reason (ADR-038), as is one aimed at a
//! resource answered as absent (ADR-047) or sending in its body an
//! identifier that designates nothing the company has (ADR-054).

mod absences;
mod activity;
mod approval_routing;
mod assignments;
mod audit_chain;
mod audit_export;
mod autonomy;
mod connector_applications;
mod connector_catalog;
mod connector_oauth;
pub(crate) mod connectors;
mod decisions;
mod embedding;
mod evaluation_settings;
mod gateways;
mod getting_started;
mod hourly_cost;
mod identity_providers;
mod knowledge_shares;
mod llm;
mod memory_settings;
mod mission_settings;
mod model_escalation;
mod model_presets;
mod model_supply;
mod organization;
mod policies;
mod policy_proposals;
mod processing_register;
mod retention;
mod roles;
mod scim;
mod scim_group_roles;
mod second_factor_policy;
mod skill_catalog;
mod skill_eval_cases;
mod skill_evaluations;
mod skills;
mod users;

use axum::Router;
use axum::middleware::from_fn_with_state;
use axum::routing::{delete, get, patch, post, put};

use crate::app::AppState;
use crate::plugins::refusal_audit::audit_refusals;

pub fn routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/admin/organization", get(organization::organization))
        .route("/admin/org-units", post(organization::create))
        .route(
            "/admin/org-units/{id}",
            patch(organization::update).delete(organization::remove),
        )
        .route("/admin/users", get(users::list).post(users::create))
        .route("/admin/users/{id}", patch(users::update))
        .route("/admin/users/{id}/password", post(users::reset))
        .route("/admin/users/{id}/password-link", post(users::send_link))
        .route(
            "/admin/users/{id}/second-factor",
            delete(users::reset_second_factor_of),
        )
        .route("/admin/users/{id}/invitation", post(users::invite))
        .route("/admin/users/{id}/erasure", post(users::erase))
        .route("/admin/users/{id}/assignments", post(assignments::grant))
        .route(
            "/admin/users/{id}/absence",
            get(absences::show)
                .put(absences::declare)
                .delete(absences::end),
        )
        .route("/admin/assignments/{id}", delete(assignments::revoke))
        .route("/admin/roles", get(roles::list).post(roles::create))
        .route(
            "/admin/roles/{id}",
            patch(roles::update).delete(roles::remove),
        )
        .route(
            "/admin/knowledge-shares",
            get(knowledge_shares::list).post(knowledge_shares::create),
        )
        .route(
            "/admin/knowledge-shares/{id}",
            delete(knowledge_shares::remove),
        )
        .route(
            "/admin/policies",
            get(policies::list).post(policies::create),
        )
        .route(
            "/admin/policies/{id}",
            patch(policies::update).delete(policies::remove),
        )
        .route(
            "/admin/policy-proposals",
            get(policy_proposals::list).post(policy_proposals::create),
        )
        .route(
            "/admin/policy-proposals/{id}/approval",
            post(policy_proposals::approve),
        )
        .route(
            "/admin/policy-proposals/{id}/rejection",
            post(policy_proposals::reject),
        )
        .route(
            "/admin/policy-proposals/{id}/withdrawal",
            post(policy_proposals::withdraw),
        )
        .route(
            "/admin/approval-routing",
            get(approval_routing::show).put(approval_routing::update),
        )
        .route("/admin/autonomy", get(autonomy::show).put(autonomy::update))
        .route(
            "/admin/hourly-cost",
            get(hourly_cost::show).put(hourly_cost::update),
        )
        .route(
            "/admin/llm",
            get(llm::show).put(llm::configure).delete(llm::reset),
        )
        .route("/admin/llm/test", post(llm::test))
        .route(
            "/admin/llm/verification",
            put(llm::configure_verification).delete(llm::reset_verification),
        )
        .route("/admin/llm/verification/test", post(llm::test_verification))
        .route(
            "/admin/embedding",
            get(embedding::show)
                .put(embedding::configure)
                .delete(embedding::reset),
        )
        .route("/admin/embedding/test", post(embedding::test))
        .route(
            "/admin/memory-settings",
            get(memory_settings::show).put(memory_settings::update),
        )
        .route(
            "/admin/mission-settings",
            get(mission_settings::show)
                .put(mission_settings::update)
                .delete(mission_settings::reset),
        )
        .route(
            "/admin/evaluation-settings",
            get(evaluation_settings::show)
                .put(evaluation_settings::update)
                .delete(evaluation_settings::reset),
        )
        .route("/admin/model-supply", get(model_supply::show))
        .route("/admin/getting-started", get(getting_started::show))
        .route(
            "/admin/decisions",
            get(decisions::show)
                .put(decisions::update)
                .delete(decisions::reset),
        )
        .route("/admin/decisions/test", post(decisions::test))
        .route("/admin/llm/presets", get(model_presets::show))
        .route("/admin/llm/preset", put(model_presets::apply))
        .route(
            "/admin/model-escalation",
            get(model_escalation::show)
                .put(model_escalation::update)
                .delete(model_escalation::reset),
        )
        .route(
            "/admin/retention",
            get(retention::show).put(retention::update),
        )
        .route("/admin/processing-register", get(processing_register::show))
        .route(
            "/admin/second-factor",
            get(second_factor_policy::show).put(second_factor_policy::update),
        )
        .route(
            "/admin/connectors",
            get(connectors::list).post(connectors::create),
        )
        .route(
            "/admin/connectors/{id}",
            patch(connectors::update).delete(connectors::remove),
        )
        .route("/admin/connector-catalog", get(connector_catalog::show))
        .route(
            "/admin/connector-catalog/additions",
            post(connector_catalog::add),
        )
        .route("/admin/connectors/trial", post(connectors::trial))
        .route("/admin/connectors/rest", post(connectors::create_rest))
        .route(
            "/admin/connectors/microsoft365",
            post(connector_applications::create_microsoft365),
        )
        .route(
            "/admin/connectors/google-workspace",
            post(connector_applications::create_google_workspace),
        )
        .route(
            "/admin/connectors/mail-server",
            post(connector_applications::create_mail_server),
        )
        .route(
            "/admin/connectors/rest/import",
            post(connectors::import_rest),
        )
        .route("/admin/gateways", get(gateways::list))
        .route("/admin/gateways/slack", post(gateways::create_slack))
        .route("/admin/gateways/telegram", post(gateways::create_telegram))
        .route("/admin/gateways/teams", post(gateways::create_teams))
        .route(
            "/admin/gateways/{id}",
            patch(gateways::update).delete(gateways::remove),
        )
        .route("/admin/gateways/{id}/check", post(gateways::check))
        .route(
            "/admin/identity-providers",
            get(identity_providers::list).post(identity_providers::create),
        )
        .route(
            "/admin/identity-providers/{id}",
            patch(identity_providers::update).delete(identity_providers::remove),
        )
        .route(
            "/admin/identity-providers/domain-proofs",
            post(identity_providers::prove_domain),
        )
        .route("/admin/connectors/{id}/test", post(connectors::test))
        .route(
            "/admin/connectors/{id}/oauth",
            put(connector_oauth::declare).delete(connector_oauth::remove),
        )
        .route(
            "/admin/connectors/{id}/oauth/holder",
            put(connector_oauth::set_holder),
        )
        .route(
            "/admin/connectors/{id}/oauth/authorization",
            post(connector_oauth::start).delete(connector_oauth::remove_authorized),
        )
        .route(
            "/admin/connectors/oauth/callback",
            get(connector_oauth::callback),
        )
        .route("/admin/skill-catalog", get(skill_catalog::show))
        .route("/admin/skill-catalog/additions", post(skill_catalog::add))
        .route("/admin/skill-catalog/updates", post(skill_catalog::prepare))
        .route("/admin/skills", get(skills::list).post(skills::create))
        .route(
            "/admin/skills/{id}",
            get(skills::show)
                .patch(skills::update)
                .delete(skills::remove),
        )
        .route("/admin/skills/{id}/versions", post(skills::add_version))
        .route(
            "/admin/skills/{id}/activation",
            put(skills::activate).delete(skills::retire),
        )
        .route("/admin/skills/{id}/rejection", post(skills::reject))
        .route("/admin/skills/{id}/time-saved", put(skills::time_saved))
        .route("/admin/skills/{id}/cases", post(skill_eval_cases::create))
        .route(
            "/admin/skill-cases/{id}",
            put(skill_eval_cases::update).delete(skill_eval_cases::remove),
        )
        .route(
            "/admin/skills/{id}/evaluations",
            get(skill_evaluations::list).post(skill_evaluations::launch),
        )
        .route(
            "/admin/skill-evaluations/{id}",
            get(skill_evaluations::show),
        )
        .route("/admin/audit", get(activity::audit))
        .route("/admin/audit/verifications", post(audit_chain::verify))
        .route(
            "/admin/audit/export-tokens",
            get(audit_export::list).post(audit_export::create),
        )
        .route(
            "/admin/audit/export-tokens/{id}",
            delete(audit_export::remove),
        )
        .route("/admin/scim/tokens", get(scim::list).post(scim::create))
        .route("/admin/scim/tokens/{id}", delete(scim::remove))
        .route("/admin/scim/groups", get(scim_group_roles::list))
        .route(
            "/admin/scim/groups/{id}/members",
            get(scim_group_roles::members),
        )
        .route(
            "/admin/scim/groups/{id}/roles",
            post(scim_group_roles::give),
        )
        .route(
            "/admin/scim/group-roles/{id}",
            delete(scim_group_roles::withdraw),
        )
        .route("/admin/usage", get(activity::usage))
        // Last: a route layer only wraps the routes declared before it.
        .route_layer(from_fn_with_state(state.clone(), audit_refusals))
}
