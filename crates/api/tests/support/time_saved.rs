//! Requests as the ledger of the time saved records them (ADR-245): runs
//! ended as their engine ends them, with the skills they loaded and the
//! actions they had validated, written straight to the database; and the
//! answer a request has, as the application shows it.

use axum::http::StatusCode;
use mimorya_db::repositories::request_outcomes::{RequestOutcomeRow, request_outcome};
use serde_json::{Value, json};
use uuid::Uuid;

use super::recovery::stopped_run;
use super::{Client, TestApi};

pub const SKILLS: &str = "/admin/skills";

/// A run of `user` left running, as one under way.
pub async fn running(api: &TestApi, tenant_id: Uuid, user_id: Uuid) -> Uuid {
    stopped_run(api, tenant_id, user_id, None, None, &[]).await
}

/// A sub-agent's run, under `parent`.
pub async fn sub_run(api: &TestApi, tenant_id: Uuid, user_id: Uuid, parent: Uuid) -> Uuid {
    let child = running(api, tenant_id, user_id).await;
    execute(
        api,
        tenant_id,
        "update agent_runs set parent_run_id = $2 where id = $1",
        child,
        Some(parent),
    )
    .await;
    child
}

/// Ends the run `run` with `status`, as its engine would.
pub async fn end(api: &TestApi, tenant_id: Uuid, run: Uuid, status: &str) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query("update agent_runs set status = $2, finished_at = now() where id = $1")
        .bind(run)
        .bind(status)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// `run` loaded the skill `name`, or tried to.
pub async fn loaded(api: &TestApi, tenant_id: Uuid, run: Uuid, name: &str, status: &str) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query(
        "insert into tool_invocations (tenant_id, run_id, tool_call_id, tool_name, input, \
         decision, status) values ($1, $2, gen_random_uuid()::text, 'skill_read', $3, 'allow', $4)",
    )
    .bind(tenant_id)
    .bind(run)
    .bind(json!({ "name": name }))
    .bind(status)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

/// An action of `run`, for `user_id`, decided `status`.
pub async fn decided(api: &TestApi, tenant_id: Uuid, run: Uuid, user_id: Uuid, status: &str) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query(
        "insert into approvals (tenant_id, run_id, requested_for_user_id, tool_name, \
         tool_call_id, action_summary, payload, risk, reason, status) \
         values ($1, $2, $3, 'planning_apply', gen_random_uuid()::text, 'Appliquer', '{}', \
         'write', 'Écriture', $4)",
    )
    .bind(tenant_id)
    .bind(run)
    .bind(user_id)
    .bind(status)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

/// What the request `run` came to, as its company reads it.
pub async fn outcome(api: &TestApi, tenant_id: Uuid, run: Uuid) -> Option<RequestOutcomeRow> {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    let row = request_outcome(&mut tx, run).await.unwrap();
    tx.commit().await.unwrap();
    row
}

/// Runs `sql` in the company's transaction on `id`, with `other`.
pub async fn execute(api: &TestApi, tenant_id: Uuid, sql: &str, id: Uuid, other: Option<Uuid>) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query(sql)
        .bind(id)
        .bind(other)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// A skill of the company, active, saving `minutes` a use; its id.
pub async fn skill(paul: &Client<'_>, name: &str, minutes: Option<i32>) -> String {
    let created = paul
        .post(
            SKILLS,
            json!({
                "name": name,
                "description": "Relancer un client dont l’intervention attend une pièce.",
                "content": "# Relance\n1. Écrire au client.",
            }),
        )
        .await;
    assert!(created.status.is_success(), "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_owned();
    let activated = paul
        .put(
            &format!("{SKILLS}/{id}/activation"),
            json!({ "version": 1 }),
        )
        .await;
    assert!(activated.status.is_success(), "{}", activated.text());
    let set = paul
        .put(
            &format!("{SKILLS}/{id}/time-saved"),
            json!({ "minutesSaved": minutes }),
        )
        .await;
    assert!(set.status.is_success(), "{}", set.text());
    id
}

/// Retires then deletes the company's skill `id`.
pub async fn remove(paul: &Client<'_>, id: &str) {
    paul.delete(&format!("{SKILLS}/{id}/activation")).await;
    let deleted = paul.delete(&format!("{SKILLS}/{id}")).await;
    assert!(deleted.status.is_success(), "{}", deleted.text());
}

/// The answer `client` gives on the request `run`.
pub async fn answer(client: &Client<'_>, run: Uuid, minutes: i32) -> super::TestResponse {
    client
        .put(
            &format!("/runs/{run}/time-saved"),
            json!({ "minutes": minutes }),
        )
        .await
}

/// The answer on the request `run` of the conversation `conversation`, as
/// the application shows it to `client`; null when none, or when the
/// request takes none.
pub async fn feedback(client: &Client<'_>, conversation: Uuid, run: Uuid) -> Value {
    let shown = client.get(&format!("/conversations/{conversation}")).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.text());
    let shown = shown.json();
    (shown["feedback"].as_array().expect("its answers").iter())
        .find(|f| f["runId"] == run.to_string())
        .map_or(Value::Null, |f| f["minutes"].clone())
}
