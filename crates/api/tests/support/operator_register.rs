//! The operator's record as processor as the tests draw it (ADR-244), with
//! what a running application holds, and the contact details it names.

use mimorya_api::services::admin::RegisterSources;
use mimorya_api::services::provisioning::{CompanyRecord, processor_register};
use mimorya_core::DomainError;
use mimorya_core::processing_register::ContactInput;
use serde_json::Value;
use uuid::Uuid;

use super::TestApi;

/// The record of every company, or of the one `slug` names.
pub async fn draw(api: &TestApi, slug: Option<&str>) -> anyhow::Result<Vec<CompanyRecord>> {
    let services = &api.app.services;
    let sources = RegisterSources {
        db: &services.db,
        llm: &services.llm,
        embeddings: &services.embeddings,
        mailer: services.mailer.is_some(),
        mail: services.config.mail.as_ref(),
    };
    processor_register(&sources, slug).await
}

/// The record of the company `slug`, drawn with every other.
pub fn of<'a>(records: &'a [CompanyRecord], slug: &str) -> &'a CompanyRecord {
    records
        .iter()
        .find(|company| company.slug == slug)
        .unwrap_or_else(|| panic!("no record of {slug}"))
}

pub fn input() -> ContactInput {
    ContactInput {
        legal_name: "Acme Industrie SAS".into(),
        address: "1 rue de la Paix, 75002 Paris".into(),
        contact: "rgpd@acme.example".into(),
        representative: None,
        protection_officer: Some("Claire Dubois, dpo@acme.example".into()),
    }
}

/// The refusal `result` ends in.
pub fn refusal<T: std::fmt::Debug>(result: anyhow::Result<T>) -> DomainError {
    result
        .expect_err("a refusal")
        .downcast::<DomainError>()
        .expect("a domain error")
}

/// The metadata of the company's audit entries of `action` by `system`,
/// in their order.
pub async fn audited(api: &TestApi, tenant_id: Uuid, action: &str) -> Vec<Value> {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    let entries = sqlx::query_scalar(
        "select metadata from audit_log where action = $1 and actor_type = 'system' \
         and resource_type = 'tenant' and resource_id = $2::text order by id",
    )
    .bind(action)
    .bind(tenant_id)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    entries
}
