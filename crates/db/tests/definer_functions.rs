//! The only functions that read or write across companies (`auth_*`,
//! `system_*`) run as their owner (`SECURITY DEFINER`) with a fixed search
//! path, and only the application role may call them: nobody through
//! `PUBLIC`. A new one must join the list knowingly.

mod support;

const EXPECTED: [&str; 58] = [
    "auth_audit_export_token",
    "auth_domain_held_elsewhere",
    "auth_find_identity_provider",
    "auth_find_identity_provider_link",
    "auth_find_invitation",
    "auth_find_login",
    "auth_find_login_challenge",
    "auth_find_password_reset",
    "auth_gateway_tenant",
    "auth_inbound_hook_tenant",
    "auth_resolve_session",
    "auth_scim_token",
    "system_applied_migrations",
    "system_approval_reminder_runs",
    "system_audit_log_tenants",
    "system_audit_purge_candidates",
    "system_companies",
    "system_due_scheduled_tasks",
    "system_expired_run_leases",
    "system_fail_stale_runs",
    "system_find_tenant",
    "system_gateway_approvals_to_notify",
    "system_overdue_approval_runs",
    "system_pending_skill_evaluations",
    "system_purge_ended_approval_delegations",
    "system_purge_ended_sessions",
    "system_purge_expired_password_resets",
    "system_purge_gateway_events",
    "system_purge_gateway_link_codes",
    "system_purge_idle_conversations",
    "system_purge_notice_cards",
    "system_purge_old_audit_entries",
    "system_purge_old_messages",
    "system_purge_old_outcomes",
    "system_purge_old_usage",
    "system_purge_policy_proposals",
    "system_purge_rate_limits",
    "system_purge_retained_memories",
    "system_purge_second_factor_leftovers",
    "system_purge_skill_evaluations",
    "system_purge_unsent_attachments",
    "system_queued_runs",
    "system_rate_limit_distinct",
    "system_rate_limit_hit",
    "system_rate_limit_release",
    "system_seal_audit_entries",
    "system_supplied_companies",
    "system_tenants_awaiting_document_labels",
    "system_tenants_awaiting_embeddings",
    "system_unannounced_policy_proposals",
    "system_unannounced_skill_proposals",
    "system_unnotified_approval_runs",
    "system_unnotified_hook_runs",
    "system_unnotified_mission_ends",
    "system_unnotified_mission_runs",
    "system_unnotified_scheduled_runs",
    "system_unreplied_gateway_events",
    "system_value_reports_due",
];

#[derive(sqlx::FromRow)]
struct DefinerFunction {
    name: String,
    search_path: Option<Vec<String>>,
    public_may_execute: bool,
    app_may_execute: bool,
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_known_definer_functions_exist_and_only_the_application_calls_them() {
    let urls = support::urls(|_| {});
    let db = support::connect(&urls.owner).await;
    let functions: Vec<DefinerFunction> = sqlx::query_as(
        "select p.proname::text as name, p.proconfig as search_path, \
         (p.proacl is null or exists (select 1 from aclexplode(p.proacl) a \
            where a.grantee = 0 and a.privilege_type = 'EXECUTE')) as public_may_execute, \
         has_function_privilege('mimorya_app', p.oid, 'EXECUTE') as app_may_execute \
         from pg_proc p join pg_namespace n on n.oid = p.pronamespace \
         where n.nspname = 'public' and p.prosecdef order by 1",
    )
    .fetch_all(db.pool())
    .await
    .unwrap();

    let names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, EXPECTED);
    for function in &functions {
        assert_eq!(
            function.search_path.as_deref(),
            Some(&["search_path=public, pg_temp".to_string()][..]),
            "{}",
            function.name
        );
        assert!(
            !function.public_may_execute,
            "{} callable by PUBLIC",
            function.name
        );
        assert!(
            function.app_may_execute,
            "{} not callable by the application",
            function.name
        );
    }
}
