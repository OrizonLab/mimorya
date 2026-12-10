//! Lists showing only their most recent entries say so (ADR-238): the
//! conversations, a conversation's messages, the memory, the history and
//! the validations, each filled to its limit, are listed whole; with one
//! older entry more, they are cut, that entry left out and the limit said.
//! Among validations, one still waiting for a decision is listed before
//! decided ones, however old. What the reader is not shown, a proposal they
//! may not validate or a request they may not decide, counts neither in the
//! cut nor in what is listed.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, unit, user};
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::companies::create;
use support::{Client, TestApi, owner_url};
use uuid::Uuid;

/// Runs `statement` as the database's owner, bound to the company, the
/// person and a count, in that order.
async fn insert(statement: &str, tenant_id: Uuid, person: Uuid, count: i32) {
    let owner = sqlx::PgPool::connect(owner_url()).await.unwrap();
    sqlx::query(statement)
        .bind(tenant_id)
        .bind(person)
        .bind(count)
        .execute(&owner)
        .await
        .unwrap();
    owner.close().await;
}

/// The list `key` that `client` reads at `path`, and its `cutAt`.
async fn listed(client: &Client<'_>, path: &str, key: &str) -> (Vec<Value>, Value) {
    let read = client.get(path).await;
    assert_eq!(read.status, StatusCode::OK, "{path}: {}", read.text());
    let body = read.json();
    (body[key].as_array().unwrap().clone(), body["cutAt"].clone())
}

fn has(list: &[Value], field: &str, text: &str) -> bool {
    list.iter().any(|entry| entry[field] == text)
}

/// A new company, so that what it lists is only what the test writes, and
/// its first administrator, signed in.
async fn company<'a>(api: &'a TestApi, slug: &str) -> (Uuid, Uuid, Client<'a>) {
    let acme = create(api, slug, &format!("jeanne.martin@{slug}.example")).await;
    let accepted = accept(api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    (acme.tenant_id, acme.admin_id, api.session_from(&accepted))
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn conversations_and_messages_say_older_ones_are_left_out() {
    let api = TestApi::start().await;
    let (tenant_id, jeanne, client) = company(&api, "acme-listes").await;

    // A hundred conversations, each updated a minute before the previous.
    insert(
        "insert into conversations (tenant_id, owner_user_id, title, updated_at) \
         select $1, $2, 'Conversation ' || rank, now() - make_interval(mins => rank) \
         from generate_series(1, $3) as rank",
        tenant_id,
        jeanne,
        100,
    )
    .await;
    let (whole, cut_at) = listed(&client, "/conversations", "conversations").await;
    assert_eq!((whole.len(), cut_at), (100, Value::Null));
    insert(
        "insert into conversations (tenant_id, owner_user_id, title, updated_at) \
         select $1, $2, 'La plus ancienne', now() - interval '1 day' \
         from generate_series(1, $3)",
        tenant_id,
        jeanne,
        1,
    )
    .await;
    let (cut, cut_at) = listed(&client, "/conversations", "conversations").await;
    assert_eq!((cut.len(), cut_at), (100, Value::from(100)));
    assert!(!has(&cut, "title", "La plus ancienne"));

    // Two hundred messages, each a second after the previous.
    let created = client.post("/conversations", json!({})).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let conversation: Uuid = id.parse().unwrap();
    let messages = "insert into messages (tenant_id, conversation_id, role, content, created_at) \
         select $1, $2, 'user', 'Message ' || rank, now() - make_interval(secs => $3 - rank) \
         from generate_series(1, $3) as rank";
    insert(messages, tenant_id, conversation, 200).await;
    let detail = client.get(&format!("/conversations/{id}")).await.json();
    assert_eq!(detail["messages"].as_array().unwrap().len(), 200);
    assert_eq!(detail["messagesLeftOut"], 0);
    insert(
        "insert into messages (tenant_id, conversation_id, role, content, created_at) \
         select $1, $2, 'user', 'Le tout premier', now() - interval '1 day' \
         from generate_series(1, $3)",
        tenant_id,
        conversation,
        1,
    )
    .await;
    let detail = client.get(&format!("/conversations/{id}")).await.json();
    let shown = detail["messages"].as_array().unwrap();
    assert_eq!(shown.len(), 200);
    assert_eq!(detail["messagesLeftOut"], 1);
    assert!(!has(shown, "content", "Le tout premier"));
    assert_eq!(shown[0]["content"], "Message 1");
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn memory_history_and_validations_say_older_ones_are_left_out() {
    let api = TestApi::start().await;
    let (tenant_id, jeanne, client) = company(&api, "acme-listes-bis").await;

    // Two hundred personal memories.
    let memory = "insert into memory_items (tenant_id, scope, owner_user_id, kind, title, \
         content, source, updated_at) \
         select $1, 'user', $2, 'preference', 'Mémoire ' || rank, 'contenu', '{\"type\": \"manual\"}', \
         now() - make_interval(mins => rank) from generate_series(1, $3) as rank";
    insert(memory, tenant_id, jeanne, 200).await;
    let (whole, cut_at) = listed(&client, "/memory", "items").await;
    assert_eq!((whole.len(), cut_at), (200, Value::Null));
    insert(
        &memory
            .replace("'Mémoire ' || rank", "'La plus ancienne'")
            .replace("mins => rank", "days => 1"),
        tenant_id,
        jeanne,
        1,
    )
    .await;
    let (cut, cut_at) = listed(&client, "/memory", "items").await;
    assert_eq!((cut.len(), cut_at), (200, Value::from(200)));
    assert!(!has(&cut, "title", "La plus ancienne"));

    // Fifty requests in the history.
    let runs = "insert into agent_runs (tenant_id, initiated_by_user_id, on_behalf_of_user_id, \
         objective, budget, status, created_at) \
         select $1, $2, $2, 'Demande ' || rank, '{}', 'completed', \
         now() - make_interval(mins => rank) from generate_series(1, $3) as rank";
    insert(runs, tenant_id, jeanne, 50).await;
    let (whole, cut_at) = listed(&client, "/runs", "runs").await;
    assert_eq!((whole.len(), cut_at), (50, Value::Null));
    let oldest = runs
        .replace("'Demande ' || rank", "'La plus ancienne'")
        .replace("mins => rank", "days => 1");
    insert(&oldest, tenant_id, jeanne, 1).await;
    let (cut, cut_at) = listed(&client, "/runs", "runs").await;
    assert_eq!((cut.len(), cut_at), (50, Value::from(50)));
    assert!(!has(&cut, "objective", "La plus ancienne"));

    // A hundred decided validations, of the latest request.
    let run: Uuid = whole[0]["id"].as_str().unwrap().parse().unwrap();
    let approvals = "insert into approvals (tenant_id, run_id, requested_for_user_id, tool_name, \
         tool_call_id, action_summary, payload, risk, reason, status, created_at) \
         select $1, (select id from agent_runs where objective = 'Demande 1' and tenant_id = $1), \
         $2, 'demo_tool', 'appel-' || rank, 'Action ' || rank, '{}', 'write', 'raison', \
         'approved', now() - make_interval(mins => rank) from generate_series(1, $3) as rank";
    insert(approvals, tenant_id, jeanne, 100).await;
    let all = "/approvals?status=all";
    let (whole, cut_at) = listed(&client, all, "approvals").await;
    assert_eq!((whole.len(), cut_at), (100, Value::Null));
    assert!(whole.iter().all(|a| a["runId"] == run.to_string()));
    // One more, older than all, but still waiting: listed first, the oldest
    // decided one left out instead.
    let pending = approvals
        .replace("'appel-' || rank", "'appel-attente'")
        .replace("'Action ' || rank", "'En attente'")
        .replace(
            "'approved', now() - make_interval(mins => rank)",
            "'pending', now() - interval '1 day'",
        );
    insert(&pending, tenant_id, jeanne, 1).await;
    let (cut, cut_at) = listed(&client, all, "approvals").await;
    assert_eq!((cut.len(), cut_at), (100, Value::from(100)));
    assert!(has(&cut, "actionSummary", "En attente"));
    assert!(!has(&cut, "actionSummary", "Action 100"));
    assert!(has(&cut, "actionSummary", "Action 99"));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn proposals_a_reader_may_not_validate_count_for_nothing() {
    let api = TestApi::start().await;
    // Lucas reads his team's memory but may not validate what is proposed
    // there; Julien, its lead, may.
    let lucas = api.sign_in(user::LUCAS).await;
    let julien = api.sign_in(user::JULIEN).await;
    let team = "insert into memory_items (tenant_id, scope, org_unit_id, kind, title, content, \
         source, status) select $1, 'org_unit', $2, 'fact', 'Proposition ' || rank, \
         'contenu', '{\"type\": \"manual\"}', 'proposed' \
         from generate_series(1, $3) as rank";
    insert(team, tenant::ID, unit::TEAM_NORTH, 50).await;
    let (julien_reads, _) = listed(&julien, "/memory", "items").await;
    assert!(has(&julien_reads, "title", "Proposition 1"));

    // His own memories, older, up to the limit with what he read before.
    let (before, _) = listed(&lucas, "/memory", "items").await;
    assert!(!has(&before, "title", "Proposition 1"));
    let own = "insert into memory_items (tenant_id, scope, owner_user_id, kind, title, \
         content, source, updated_at) \
         select $1, 'user', $2, 'preference', 'Mémoire ' || rank, 'contenu', \
         '{\"type\": \"manual\"}', now() - make_interval(days => 1, mins => rank) \
         from generate_series(1, $3) as rank";
    let missing = 200 - i32::try_from(before.len()).unwrap();
    insert(own, tenant::ID, user::LUCAS, missing).await;
    // The fifty newer proposals read and passed over: complete.
    let (whole, cut_at) = listed(&lucas, "/memory", "items").await;
    assert_eq!((whole.len(), cut_at), (200, Value::Null));
    assert!(!has(&whole, "title", "Proposition 1"));
    // One more of his own, older still: cut, as many listed as said.
    insert(
        &own.replace("'Mémoire ' || rank", "'La plus ancienne'")
            .replace("days => 1, mins => rank", "days => 2"),
        tenant::ID,
        user::LUCAS,
        1,
    )
    .await;
    let (cut, cut_at) = listed(&lucas, "/memory", "items").await;
    assert_eq!((cut.len(), cut_at), (200, Value::from(200)));
    assert!(!has(&cut, "title", "La plus ancienne"));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn validations_a_reader_may_not_decide_count_for_nothing() {
    let api = TestApi::start().await;
    let lucas = api.sign_in(user::LUCAS).await;
    let all = "/approvals?status=all";
    insert(
        "insert into agent_runs (tenant_id, initiated_by_user_id, on_behalf_of_user_id, \
         objective, budget, status) select $1, $2, $2, 'Demande de Lucas', '{}', 'completed' \
         from generate_series(1, $3)",
        tenant::ID,
        user::LUCAS,
        1,
    )
    .await;
    let run = "(select id from agent_runs where objective = 'Demande de Lucas' and tenant_id = $1)";
    // Fifty waiting for Julien's request, named to Lucas, who may not
    // decide for him: listed first, were he shown them.
    let hidden = format!(
        "insert into approvals (tenant_id, run_id, requested_for_user_id, approver_user_id, \
         routing, tool_name, tool_call_id, action_summary, payload, risk, reason, status) \
         select $1, {run}, '{julien}', $2, 'manager', 'demo_tool', 'cachee-' || rank, \
         'Cachée ' || rank, '{{}}', 'write', 'raison', 'pending' \
         from generate_series(1, $3) as rank",
        julien = user::JULIEN,
    );
    insert(&hidden, tenant::ID, user::LUCAS, 50).await;
    let (before, _) = listed(&lucas, all, "approvals").await;
    assert!(!has(&before, "actionSummary", "Cachée 1"));

    // His own, decided, older, up to the limit with those he read before.
    let own = format!(
        "insert into approvals (tenant_id, run_id, requested_for_user_id, tool_name, \
         tool_call_id, action_summary, payload, risk, reason, status, created_at) \
         select $1, {run}, $2, 'demo_tool', 'appel-' || rank, 'Action ' || rank, '{{}}', \
         'write', 'raison', 'approved', now() - make_interval(days => 1, mins => rank) \
         from generate_series(1, $3) as rank"
    );
    let missing = 100 - i32::try_from(before.len()).unwrap();
    insert(&own, tenant::ID, user::LUCAS, missing).await;
    let (whole, cut_at) = listed(&lucas, all, "approvals").await;
    assert_eq!((whole.len(), cut_at), (100, Value::Null));
    assert!(!has(&whole, "actionSummary", "Cachée 1"));
    // One more of his own, older still: cut, as many listed as said.
    let oldest = own
        .replace("'appel-' || rank", "'appel-ancien'")
        .replace("'Action ' || rank", "'La plus ancienne'")
        .replace("days => 1, mins => rank", "days => 2");
    insert(&oldest, tenant::ID, user::LUCAS, 1).await;
    let (cut, cut_at) = listed(&lucas, all, "approvals").await;
    assert_eq!((cut.len(), cut_at), (100, Value::from(100)));
    assert!(!has(&cut, "actionSummary", "La plus ancienne"));
}
