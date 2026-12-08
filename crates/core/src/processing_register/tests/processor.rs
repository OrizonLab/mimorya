use super::{bare, own};
use crate::processing_register::*;

fn supplied(provider: &str) -> ModelService {
    ModelService {
        provider: provider.into(),
        server_host: None,
        chosen_by: ChosenBy::Operator,
    }
}

fn input() -> ContactInput {
    ContactInput {
        legal_name: " Néo Maintenance SAS ".into(),
        address: "12 rue des Lilas, 69003 Lyon".into(),
        contact: "dpo@neo-maintenance.example".into(),
        representative: None,
        protection_officer: Some("Claire Dubois, dpo@neo-maintenance.example".into()),
    }
}

fn named(recipients: &[Recipient]) -> Vec<(&str, &str, ChosenBy)> {
    recipients
        .iter()
        .map(|r| (r.name.as_str(), r.role.as_str(), r.chosen_by))
        .collect()
}

#[test]
fn a_bare_company_has_its_categories_and_measures_and_nothing_supplied_or_transferred() {
    let facts = bare();
    let company = register(&facts);
    let (activities, measures) = (company.activities.clone(), company.measures.clone());
    let record = processor_record(company);
    assert_eq!(record.controller, "Néo Maintenance");
    assert_eq!(record.contact, None);
    let names: Vec<&str> = activities.iter().map(|activity| activity.name).collect();
    assert_eq!(record.categories, names);
    assert_eq!(record.measures, measures);
    assert!(record.supplied.is_empty());
    assert!(record.transfers.is_empty());
    assert!(record.to_check.is_empty());
}

#[test]
fn each_service_is_named_once_with_each_of_its_uses() {
    let mut facts = bare();
    facts.runs_model = Some(supplied("anthropic"));
    facts.embeddings = Some(own("mistral"));
    facts.mail_relay = Some(MailRelay {
        host: Some("smtp.operator.example".into()),
    });
    facts.connectors = vec![ConnectorFact {
        kind: ConnectorKind::Microsoft365,
        name: "Outlook".into(),
        enabled: true,
        kept: KeptData::default(),
        hosts: Vec::new(),
    }];
    let record = processor_record(register(&facts));

    let supplied = named(&record.supplied);
    let services: Vec<&str> = supplied.iter().map(|(name, ..)| *name).collect();
    assert_eq!(
        services,
        [
            "Relais d’envoi des e-mails de l’exploitant (smtp.operator.example)",
            "Anthropic",
        ]
    );
    assert!(supplied.iter().all(|(.., by)| *by == ChosenBy::Operator));
    // The same model, in each activity it serves: named once, its uses
    // joined, none twice.
    let anthropic = record
        .supplied
        .iter()
        .find(|r| r.name == "Anthropic")
        .unwrap();
    let uses: Vec<&str> = anthropic.role.split(" ; ").collect();
    assert!(uses.len() > 1, "{uses:?}");
    let mut once = uses.clone();
    once.dedup();
    assert_eq!(once.len(), uses.len());

    // Outside the Union, whoever chose it; Mistral stays in it.
    let transfers = named(&record.transfers);
    let outside: Vec<(&str, ChosenBy)> =
        transfers.iter().map(|(name, _, by)| (*name, *by)).collect();
    assert_eq!(
        outside,
        [
            ("Anthropic", ChosenBy::Operator),
            ("Microsoft 365 (Microsoft Graph)", ChosenBy::Company),
        ]
    );
}

#[test]
fn the_same_service_chosen_by_the_company_and_supplied_by_the_operator_is_two() {
    let mut facts = bare();
    facts.runs_model = Some(supplied("anthropic"));
    facts.review_model = Some(own("anthropic"));
    let record = processor_record(register(&facts));
    let transfers: Vec<(&str, ChosenBy)> = record
        .transfers
        .iter()
        .map(|r| (r.name.as_str(), r.chosen_by))
        .collect();
    assert_eq!(
        transfers,
        [
            ("Anthropic", ChosenBy::Operator),
            ("Anthropic", ChosenBy::Company)
        ]
    );
    assert_eq!(record.supplied.len(), 1);
}

#[test]
fn contact_details_are_trimmed_and_kept_with_their_optional_parts() {
    let contact = ControllerContact::checked(input()).unwrap();
    assert_eq!(contact.legal_name, "Néo Maintenance SAS");
    assert_eq!(contact.representative, None);
    assert_eq!(
        contact.protection_officer.as_deref(),
        Some("Claire Dubois, dpo@neo-maintenance.example")
    );
}

#[test]
fn recorded_contact_details_are_shown_and_no_longer_to_complete() {
    let contact = ControllerContact::checked(input()).unwrap();
    let facts = RegisterFacts {
        contact: Some(contact.clone()),
        ..bare()
    };
    let company = register(&facts);
    // Shown in the company's own register, no longer for it to complete.
    assert_eq!(company.contact.as_ref(), Some(&contact));
    assert_eq!(company.to_complete.len(), 6);
    assert!(
        !company
            .to_complete
            .iter()
            .any(|item| item.starts_with("Coordonnées du responsable"))
    );
    let record = processor_record(company);
    assert_eq!(record.contact, Some(contact));
    // Unrecorded, the company completes them, first.
    let bare = register(&bare());
    assert!(bare.to_complete[0].starts_with("Coordonnées du responsable"));
}

#[test]
fn contact_details_are_refused_empty_too_long_or_hiding_characters() {
    let refused = |change: fn(&mut ContactInput), said: &str| {
        let mut typed = input();
        change(&mut typed);
        let refusal = ControllerContact::checked(typed).unwrap_err();
        assert_eq!(refusal.message, said);
    };
    refused(
        |typed| typed.legal_name = "  ".into(),
        "La raison sociale est vide",
    );
    refused(
        |typed| typed.address = "é".repeat(301),
        "L’adresse compte au plus 300 caractères",
    );
    refused(
        |typed| typed.contact = "dpo@example.com\nBcc: autre@example.com".into(),
        "Le contact tient sur une ligne, sans caractère invisible",
    );
    refused(
        |typed| typed.representative = Some(String::new()),
        "Le représentant est vide",
    );
    refused(
        |typed| typed.protection_officer = Some("Claire\u{200B}Dubois".into()),
        "Le délégué à la protection des données tient sur une ligne, sans caractère invisible",
    );
    // At the bound, accepted.
    let mut typed = input();
    typed.legal_name = "é".repeat(200);
    assert!(ControllerContact::checked(typed).is_ok());
}

#[test]
fn a_server_the_operator_lists_is_supplied_and_a_declared_service_is_to_check() {
    let mut facts = bare();
    // The company chose a model server among those the operator lists.
    facts.runs_model = Some(ModelService {
        provider: "ollama".into(),
        server_host: Some("ollama.interne".into()),
        chosen_by: ChosenBy::Company,
    });
    facts.embeddings = Some(own("inconnu"));
    facts.connectors = vec![ConnectorFact {
        kind: ConnectorKind::Mcp,
        name: "Docs".into(),
        enabled: true,
        kept: KeptData::default(),
        hosts: vec!["mcp.acme.example".into()],
    }];
    let record = processor_record(register(&facts));

    let supplied: Vec<(&str, ChosenBy)> = record
        .supplied
        .iter()
        .map(|r| (r.name.as_str(), r.chosen_by))
        .collect();
    assert_eq!(
        supplied,
        [(
            "Serveur de modèles désigné par l’exploitant (ollama.interne), API Ollama",
            ChosenBy::Company
        )]
    );
    assert!(record.transfers.is_empty());
    let to_check: Vec<(&str, Place)> = record
        .to_check
        .iter()
        .map(|r| (r.name.as_str(), r.place))
        .collect();
    assert_eq!(
        to_check,
        [
            ("Fournisseur « inconnu »", Place::Unknown),
            ("Serveur MCP (mcp.acme.example)", Place::DeclaredByCompany),
        ]
    );
}
