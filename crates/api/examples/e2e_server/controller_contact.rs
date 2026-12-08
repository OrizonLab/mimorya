//! The demo company's contact details as controller, recorded at start as
//! its operator would record them (`mimorya-admin set-company-contact`,
//! ADR-244), for its register to show them (`processing-register.spec.ts`,
//! ADR-255).

use mimorya_api::app::App;
use mimorya_api::services::provisioning::set_controller_contact;
use mimorya_core::demo::tenant;
use mimorya_core::processing_register::ContactInput;

pub async fn leave(app: &App) -> anyhow::Result<()> {
    let contact = ContactInput {
        legal_name: "Néo Maintenance SAS".into(),
        address: "12 avenue des Chaudières, 69003 Lyon".into(),
        contact: "rgpd@neo-maintenance.example".into(),
        representative: Some("Néo Europe GmbH, Berlin".into()),
        protection_officer: Some("Camille Roux, dpo@neo-maintenance.example".into()),
    };
    set_controller_contact(&app.services.db, tenant::SLUG, contact).await?;
    Ok(())
}
