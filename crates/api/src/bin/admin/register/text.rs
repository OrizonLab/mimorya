//! What `mimorya-admin processing-register` prints: the operator's record
//! as processor (RGPD art. 30, 2, ADR-244), company by company, after what
//! the operator alone completes.

use chrono::Utc;
use mimorya_api::mail::expiry_label;
use mimorya_api::services::provisioning::CompanyRecord;
use mimorya_core::processing_register::{
    ChosenBy, ControllerContact, PROCESSOR_TO_COMPLETE, Recipient,
};

/// The whole register, as printed.
pub fn told(records: &[CompanyRecord]) -> String {
    let mut text = format!(
        "Registre des traitements de l’exploitant, sous-traitant (RGPD, article 30, \
         paragraphe 2), tiré le {}.\n\nÀ compléter par vous :\n",
        expiry_label(Utc::now())
    );
    for item in PROCESSOR_TO_COMPLETE {
        text.push_str(&format!("  - {item}\n"));
    }
    if records.is_empty() {
        text.push_str("\nAucune entreprise sur la plateforme.\n");
    }
    for company in records {
        text.push('\n');
        text.push_str(&company_told(company));
    }
    text
}

fn company_told(company: &CompanyRecord) -> String {
    let record = &company.record;
    let suspended = if company.suspended { ", suspendue" } else { "" };
    let mut text = format!(
        "== Entreprise « {} » (sigle {}{suspended})\n",
        record.controller, company.slug
    );
    text.push_str(&contact_told(record.contact.as_ref(), &company.slug));
    text.push_str("Catégories de traitements effectués pour son compte :\n");
    for category in &record.categories {
        text.push_str(&format!("  - {category}\n"));
    }
    text.push_str("Services que vous fournissez ou désignez pour ces traitements :\n");
    text.push_str(&recipients_told(&record.supplied, "  Aucun.\n"));
    text.push_str("Transferts hors de l’Union européenne connus de la plateforme :\n");
    text.push_str(&recipients_told(&record.transfers, "  Aucun.\n"));
    text.push_str(
        "Services dont la plateforme ne connaît pas la localisation, à vérifier avec \
         l’entreprise :\n",
    );
    text.push_str(&recipients_told(&record.to_check, "  Aucun.\n"));
    text.push_str("Mesures de sécurité :\n");
    for measure in &record.measures {
        text.push_str(&format!("  - {measure}\n"));
    }
    text
}

fn contact_told(contact: Option<&ControllerContact>, slug: &str) -> String {
    let Some(contact) = contact else {
        return format!(
            "Responsable du traitement : coordonnées non enregistrées \
             (mimorya-admin set-company-contact --slug {slug} …)\n"
        );
    };
    let mut text = format!(
        "Responsable du traitement : {}, {} ; contact : {}\n",
        contact.legal_name, contact.address, contact.contact
    );
    if let Some(representative) = &contact.representative {
        text.push_str(&format!("  Représentant : {representative}\n"));
    }
    if let Some(officer) = &contact.protection_officer {
        text.push_str(&format!(
            "  Délégué à la protection des données : {officer}\n"
        ));
    }
    text
}

fn recipients_told(recipients: &[Recipient], none: &str) -> String {
    if recipients.is_empty() {
        return none.to_string();
    }
    let mut text = String::new();
    for recipient in recipients {
        let by = match recipient.chosen_by {
            ChosenBy::Company => "choisi par l’entreprise",
            ChosenBy::Operator => "fourni par vous",
        };
        text.push_str(&format!(
            "  - {} ({by}) : {}. {}\n",
            recipient.name,
            recipient.role,
            recipient.place.label()
        ));
    }
    text
}
