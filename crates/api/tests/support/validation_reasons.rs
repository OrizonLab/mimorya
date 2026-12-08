//! Why an action awaits a validation, as the messaging services show it
//! (ADR-252), in the tests: the reason of a run's requests as the decision
//! service leaves it once the run read a suspect content (ADR-213, D6).

use mimorya_core::demo::tenant;

use super::TestApi;

/// What the decision service adds to a reason once the run read a content
/// that holds instructions meant for the AI (`runtime/content_screen.rs`).
const SUSPECT: &str = " · Contenu externe suspect lu pendant cette demande";

/// Adds to the reason of each pending request of `run`, of the demo
/// company, what the decision service adds once a run read a suspect
/// content: the reason of its first request, so made.
pub async fn read_suspect_content(api: &TestApi, run: &str) -> String {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let reasons: Vec<String> = sqlx::query_scalar(
        "update approvals set reason = reason || $2 \
         where run_id = $1::uuid and status = 'pending' returning reason",
    )
    .bind(run)
    .bind(SUSPECT)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    reasons.into_iter().next().expect("a request awaiting")
}
