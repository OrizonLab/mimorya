//! A skill the demo company added from the operator's pack « Procédures
//! maison » at its version 1, since retired, the pack being at its version
//! 2 in the folder the tests give (`apps/web/e2e/skill-packs`): the
//! catalogue offers the newer version (`skill-catalog-updates.spec.ts`,
//! ADR-235).

use mimorya_api::app::App;
use mimorya_core::demo::{tenant, user};
use mimorya_db::repositories::skill_catalog::mark_from_catalog;
use mimorya_db::repositories::skills::{
    NewSkill, NewSkillVersion, activate_skill_version, insert_skill, insert_skill_version,
    retire_skill,
};

/// The pack's key and its skill's name, as `pack.json` gives them.
const PACK: &str = "procedures-maison";
const NAME: &str = "accueil-nouvel-arrivant";

pub async fn leave(app: &App) -> anyhow::Result<()> {
    let mut tx = app.services.db.begin(tenant::ID).await?;
    let skill = NewSkill {
        tenant_id: tenant::ID,
        name: NAME,
        description: "Préparer l’arrivée d’un nouveau collaborateur.",
        created_by: user::PAUL,
    };
    let id = insert_skill(&mut tx, skill).await?;
    let criteria = ["Liste le matériel à préparer.".to_owned()];
    let first = NewSkillVersion {
        tenant_id: tenant::ID,
        skill_id: id,
        content: "# Accueil d’un nouvel arrivant\n\n1. Préparer son matériel.",
        changelog: "Version 1 du catalogue « Procédures maison »",
        quality_criteria: Some(&criteria),
        model_escalation: Some(false),
        created_by: user::PAUL,
        proposed_by_run: None,
        description: None,
    };
    let version = insert_skill_version(&mut tx, first).await?;
    mark_from_catalog(&mut tx, id, PACK, version, 1).await?;
    activate_skill_version(&mut tx, id, version, user::PAUL).await?;
    retire_skill(&mut tx, id).await?;
    tx.commit().await?;
    Ok(())
}
