//! The operator's record as processor (RGPD art. 30, 2, ADR-244), for one
//! company it processes data for: the controller and its contact details,
//! the categories of processing carried out on its behalf, the services the
//! operator supplies for them, the transfers outside the European Union,
//! the services whose place the platform does not know, and the security
//! measures. Drawn from the company's own register, as it stands: a service
//! named in several activities is named once, with each use.

use super::Register;
use super::controller::ControllerContact;
use super::facts::ChosenBy;
use super::recipients::{Place, Recipient};

/// The operator's record for one company.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessorRecord {
    /// The company's name on the platform.
    pub controller: String,
    /// Its contact details, if the operator recorded them.
    pub contact: Option<ControllerContact>,
    /// The categories of processing: the activities of its register.
    pub categories: Vec<&'static str>,
    /// The services the operator supplies for it: its processors (its
    /// model on its key, its e-mail relay) and the servers it designates or
    /// runs, the company's choice among them too (a model server it lists).
    pub supplied: Vec<Recipient>,
    /// The services outside the European Union its data go to, whoever
    /// chose them.
    pub transfers: Vec<Recipient>,
    /// The services whose place the platform does not know: declared by
    /// the company, or of a provider this build does not know. Where they
    /// stand is to check with the company.
    pub to_check: Vec<Recipient>,
    pub measures: Vec<String>,
}

/// What only the operator can say of its own record.
pub const PROCESSOR_TO_COMPLETE: [&str; 4] = [
    "Vos nom et coordonnées de sous-traitant, et ceux de votre représentant et de votre \
     délégué à la protection des données",
    "Votre hébergement : son prestataire, et où sont les serveurs et les sauvegardes",
    "Le contrat de sous-traitance (article 28) passé avec chaque entreprise",
    "Les garanties de chaque transfert hors de l’Union européenne (décision d’adéquation ou \
     clauses contractuelles types) : celles des services que vous fournissez, et celles que \
     l’entreprise vous a données pour les siens",
];

/// The operator's record for the company whose register is `register`,
/// with the contact details it names.
pub fn processor_record(register: Register) -> ProcessorRecord {
    let recipients: Vec<&Recipient> = register
        .activities
        .iter()
        .flat_map(|activity| &activity.recipients)
        .collect();
    ProcessorRecord {
        controller: register.controller,
        contact: register.contact,
        categories: register
            .activities
            .iter()
            .map(|activity| activity.name)
            .collect(),
        supplied: once_each(recipients.iter().filter(|recipient| {
            recipient.chosen_by == ChosenBy::Operator
                || matches!(recipient.place, Place::OperatorServer | Place::Operator)
        })),
        transfers: once_each(
            recipients
                .iter()
                .filter(|recipient| recipient.place == Place::OutsideEuropeanUnion),
        ),
        to_check: once_each(recipients.iter().filter(|recipient| {
            matches!(recipient.place, Place::DeclaredByCompany | Place::Unknown)
        })),
        measures: register.measures,
    }
}

/// Each service once, in the order first met, with each of its uses: the
/// same service chosen by the company and supplied by the operator is two.
fn once_each<'a>(recipients: impl Iterator<Item = &'a &'a Recipient>) -> Vec<Recipient> {
    let mut each: Vec<Recipient> = Vec::new();
    for recipient in recipients {
        let same = |seen: &&mut Recipient| {
            seen.name == recipient.name
                && seen.chosen_by == recipient.chosen_by
                && seen.place == recipient.place
        };
        match each.iter_mut().find(same) {
            Some(seen) => {
                if !seen.role.split(" ; ").any(|role| role == recipient.role) {
                    seen.role = format!("{} ; {}", seen.role, recipient.role);
                }
            }
            None => each.push((*recipient).clone()),
        }
    }
    each
}
