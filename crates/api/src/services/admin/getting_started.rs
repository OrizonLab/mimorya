//! The administration's « Mise en route » (ADR-237): the steps of the
//! company's start that its reader takes, each with its permission held on
//! the whole company, and whether the company's state says each is done.
//! Whoever takes none of them is refused: the panel is not theirs. Read
//! only: hiding the panel is the reader's own choice (`interface_settings`).

use mimorya_core::DomainError;
use mimorya_core::getting_started::{CompanyState, GettingStartedStep};
use mimorya_db::Database;
use mimorya_db::repositories::getting_started::company_counts;

use super::company_wide_administrators;
use crate::services::{AccessContext, LlmService};

/// The steps the reader takes, in their order, and whether each is done.
pub async fn getting_started(
    db: &Database,
    llm: &LlmService,
    access: &AccessContext,
) -> anyhow::Result<Vec<(GettingStartedStep, bool)>> {
    let steps = GettingStartedStep::taken_by(|permission| access.holds(permission));
    if steps.is_empty() {
        return Err(DomainError::forbidden(
            "La mise en route revient à qui administre l’entreprise entière",
        )
        .into());
    }
    let tenant_id = access.subject.tenant_id;
    let mut tx = db.begin(tenant_id).await?;
    let counts = company_counts(&mut tx).await?;
    // Read only when the reader takes the step: one account at a time.
    let account_administrators = if steps.contains(&GettingStartedStep::SecondAdministrator) {
        company_wide_administrators(&mut tx, &access.engine, "user:manage")
            .await?
            .len()
    } else {
        0
    };
    tx.commit().await?;
    let company = CompanyState {
        model: llm.available(tenant_id).await,
        units: counts.units,
        accounts: counts.accounts,
        account_administrators,
        active_skills: counts.active_skills,
        enabled_connectors: counts.enabled_connectors,
    };
    Ok(steps
        .into_iter()
        .map(|step| (step, step.done(&company)))
        .collect())
}
