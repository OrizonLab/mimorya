//! `mimorya-admin` commands of the operator's record as processor (RGPD
//! art. 30, 2, ADR-244), with the application's role (`DATABASE_APP_URL`):
//! the record drawn for every company or for one, and the controller's
//! contact details of a company recorded or removed.

mod text;

use mimorya_api::AppConfig;
use mimorya_api::services::provisioning::{
    clear_controller_contact, processor_register_with, set_controller_contact,
};
use mimorya_core::processing_register::ContactInput;
use mimorya_db::Database;

use super::args::Options;

/// The commands this module reads.
pub const COMMANDS: [&str; 3] = [
    "processing-register",
    "set-company-contact",
    "clear-company-contact",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterCommand {
    /// The record of every company, or of the one named.
    Show {
        slug: Option<String>,
    },
    SetContact {
        slug: String,
        input: ContactInput,
    },
    ClearContact {
        slug: String,
    },
}

/// `command`, one of `COMMANDS`, read with its options.
pub fn parse(command: &str, options: &mut Options) -> Result<RegisterCommand, String> {
    Ok(match command {
        "processing-register" => RegisterCommand::Show {
            slug: options.take_optional("--slug"),
        },
        "set-company-contact" => RegisterCommand::SetContact {
            slug: options.take("--slug")?,
            input: ContactInput {
                legal_name: options.take("--legal-name")?,
                address: options.take("--address")?,
                contact: options.take("--contact")?,
                representative: options.take_optional("--representative"),
                protection_officer: options.take_optional("--protection-officer"),
            },
        },
        "clear-company-contact" => RegisterCommand::ClearContact {
            slug: options.take("--slug")?,
        },
        other => return Err(format!("Commande inconnue : {other}")),
    })
}

pub async fn run(
    command: RegisterCommand,
    db: &Database,
    config: &AppConfig,
) -> anyhow::Result<()> {
    match command {
        RegisterCommand::Show { slug } => {
            let records = processor_register_with(db, config, slug.as_deref()).await?;
            print!("{}", text::told(&records));
        }
        RegisterCommand::SetContact { slug, input } => {
            set_controller_contact(db, &slug, input).await?;
            println!(
                "Coordonnées du responsable de l’entreprise de sigle {} enregistrées, et \
                 tracées dans son journal d’audit sans leur contenu.",
                slug.trim()
            );
        }
        RegisterCommand::ClearContact { slug } => {
            let told = if clear_controller_contact(db, &slug).await? {
                "retirées, et le retrait tracé dans son journal d’audit"
            } else {
                "absentes : rien n’est retiré"
            };
            println!(
                "Coordonnées du responsable de l’entreprise de sigle {} {told}.",
                slug.trim()
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
