//! What `mimorya-admin processing-register` prints: the operator's record
//! as processor (RGPD art. 30, 2, ADR-244), company by company, after what
//! the operator alone completes. What a company wrote (its name, its
//! connectors' names) is printed on one line, without what would hide in it
//! or move the operator's terminal: a line break or an escape sequence never
//! adds, nor erases, a line of the register.

use chrono::Utc;
use mimorya_api::mail::expiry_label;
use mimorya_api::services::provisioning::CompanyRecord;
use mimorya_core::plain_text::is_hidden;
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
        shown(&record.controller),
        shown(&company.slug)
    );
    text.push_str(&contact_told(record.contact.as_ref(), &company.slug));
    text.push_str("Catégories de traitements effectués pour son compte :\n");
    for category in &record.categories {
        text.push_str(&format!("  - {}\n", shown(category)));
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
        text.push_str(&format!("  - {}\n", shown(measure)));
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
        shown(&contact.legal_name),
        shown(&contact.address),
        shown(&contact.contact)
    );
    if let Some(representative) = &contact.representative {
        text.push_str(&format!("  Représentant : {}\n", shown(representative)));
    }
    if let Some(officer) = &contact.protection_officer {
        text.push_str(&format!(
            "  Délégué à la protection des données : {}\n",
            shown(officer)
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
            shown(&recipient.name),
            shown(&recipient.role),
            recipient.place.label()
        ));
    }
    text
}

/// `text` on one visible line: a space for each line break or tab, nothing
/// for the other hidden characters (an escape, a direction override…).
pub(super) fn shown(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            c if c.is_whitespace() && is_hidden(c) => Some(' '),
            c if is_hidden(c) => None,
            c => Some(c),
        })
        .collect()
}
