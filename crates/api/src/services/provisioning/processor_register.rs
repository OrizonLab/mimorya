//! The operator's record as processor (RGPD art. 30, 2, ADR-244), drawn
//! for every company of the platform, or the one it names by its slug, from
//! each company's settings as they stand, as its own register is (ADR-217),
//! with the contact details the operator recorded for it. Each company is
//! read in its own transaction, under its row-level security; nothing is
//! stored. Suspended companies are drawn too: their data are still there.

use std::sync::Arc;

use mimorya_agent::llm::{PriceTable, create_provider};
use mimorya_core::DomainError;
use mimorya_core::processing_register::{
    ControllerContact, ProcessorRecord, processor_record, register,
};
use mimorya_db::Database;
use mimorya_db::repositories::controller_contacts::controller_contact;
use mimorya_db::repositories::tenants::{all_tenant_ids, tenant_identity};
use uuid::Uuid;

use super::controller_contact::{UNKNOWN, company};
use crate::config::AppConfig;
use crate::secrets::SecretStore;
use crate::services::admin::{RegisterSources, register_facts};
use crate::services::embeddings::{EmbeddingServiceOptions, default_embedding_factory};
use crate::services::invalidations::Invalidations;
use crate::services::llm::{DecisionConfig, LlmServiceOptions, default_factory};
use crate::services::{EmbeddingService, LlmService};

/// The operator's record for one company.
#[derive(Debug)]
pub struct CompanyRecord {
    pub slug: String,
    pub suspended: bool,
    pub record: ProcessorRecord,
}

/// The records of every company, in the order of their slugs, or of the
/// company whose slug is `slug` alone.
pub async fn processor_register(
    sources: &RegisterSources<'_>,
    slug: Option<&str>,
) -> anyhow::Result<Vec<CompanyRecord>> {
    if let Some(slug) = slug {
        let tenant_id = company(sources.db, slug).await?;
        // Deleted meanwhile by the operator.
        let record = company_record(sources, tenant_id)
            .await?
            .ok_or_else(|| DomainError::not_found(UNKNOWN))?;
        return Ok(vec![record]);
    }
    let companies = all_tenant_ids(sources.db.pool()).await?;
    let mut records = Vec::with_capacity(companies.len());
    for tenant_id in companies {
        // One deleted since it was listed has nothing left to record.
        if let Some(record) = company_record(sources, tenant_id).await? {
            records.push(record);
        }
    }
    Ok(records)
}

/// `processor_register`, from the operator's command line: the model and
/// embedding services the register names built from the API's
/// configuration, as a process of the application builds them. Refused
/// without the master key: a model a company calls on its own key would
/// not open, and its transfers would be left out without a word.
pub async fn processor_register_with(
    db: &Database,
    config: &AppConfig,
    slug: Option<&str>,
) -> anyhow::Result<Vec<CompanyRecord>> {
    if config.secrets.is_none() {
        return Err(DomainError::validation(
            "MIMORYA_MASTER_KEY est obligatoire : sans elle, les modèles qu’une entreprise \
             appelle sur sa propre clé ne peuvent pas être lus ; aucun registre n’a été tiré",
        )
        .into());
    }
    // No process listens to it: nothing is changed.
    let (invalidations, _unheard) = Invalidations::new();
    // The register names services, never prices.
    let prices = Arc::new(PriceTable::default());
    let llm = LlmService::new(
        db.clone(),
        LlmServiceOptions {
            platform: config.llm.as_ref().map(create_provider).transpose()?,
            platform_config: config.llm.clone(),
            secrets: SecretStore::new(config.secrets.clone()),
            listed_endpoints: config.tenant_llm_endpoints.clone(),
            factory: default_factory(),
            prices: prices.clone(),
            invalidations: invalidations.clone(),
            advisor_allowed: config.anthropic_advisor,
            decisions: DecisionConfig::new(config, None),
        },
    );
    let embeddings = EmbeddingService::new(
        db.clone(),
        EmbeddingServiceOptions {
            secrets: SecretStore::new(config.secrets.clone()),
            listed_endpoints: config.tenant_llm_endpoints.clone(),
            factory: default_embedding_factory(),
            prices,
            invalidations,
        },
    );
    let sources = RegisterSources {
        db,
        llm: &llm,
        embeddings: &embeddings,
        mailer: config.mail.is_some(),
        mail: config.mail.as_ref(),
    };
    processor_register(&sources, slug).await
}

/// The record of the company `tenant_id`, or nothing if it is gone.
async fn company_record(
    sources: &RegisterSources<'_>,
    tenant_id: Uuid,
) -> anyhow::Result<Option<CompanyRecord>> {
    let mut tx = sources.db.begin(tenant_id).await?;
    let identity = tenant_identity(&mut tx, tenant_id).await?;
    let contact = controller_contact(&mut tx).await?;
    tx.commit().await?;
    let Some((slug, name, status)) = identity else {
        return Ok(None);
    };
    let facts = register_facts(sources, tenant_id, name).await?;
    let contact = contact.map(|row| ControllerContact {
        legal_name: row.legal_name,
        address: row.address,
        contact: row.contact,
        representative: row.representative,
        protection_officer: row.protection_officer,
    });
    Ok(Some(CompanyRecord {
        slug,
        suspended: status == "suspended",
        record: processor_record(register(&facts), contact),
    }))
}
