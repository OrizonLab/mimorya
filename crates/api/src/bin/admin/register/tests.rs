//! What the register's commands read, and what the register tells.

use mimorya_api::services::provisioning::CompanyRecord;
use mimorya_core::processing_register::{
    ChosenBy, ControllerContact, PROCESSOR_TO_COMPLETE, Place, ProcessorRecord, Recipient,
};

use super::*;

fn parsed(line: &[&str]) -> Result<RegisterCommand, String> {
    let (command, rest) = line.split_first().unwrap();
    let rest: Vec<String> = rest.iter().map(|arg| (*arg).to_string()).collect();
    let mut options = Options::read(&rest)?;
    let parsed = parse(command, &mut options)?;
    options.finish()?;
    Ok(parsed)
}

#[test]
fn reads_the_register_of_every_company_or_of_one() {
    assert_eq!(
        parsed(&["processing-register"]),
        Ok(RegisterCommand::Show { slug: None })
    );
    assert_eq!(
        parsed(&["processing-register", "--slug", "acme"]),
        Ok(RegisterCommand::Show {
            slug: Some("acme".into())
        })
    );
    assert_eq!(
        parsed(&["clear-company-contact", "--slug", "acme"]),
        Ok(RegisterCommand::ClearContact {
            slug: "acme".into()
        })
    );
}

#[test]
fn reads_the_contact_details_with_their_optional_parts() {
    let required = [
        "set-company-contact",
        "--slug",
        "acme",
        "--legal-name",
        "Acme Industrie SAS",
        "--address",
        "1 rue de la Paix, 75002 Paris",
        "--contact",
        "rgpd@acme.example",
    ];
    let input = ContactInput {
        legal_name: "Acme Industrie SAS".into(),
        address: "1 rue de la Paix, 75002 Paris".into(),
        contact: "rgpd@acme.example".into(),
        representative: None,
        protection_officer: None,
    };
    assert_eq!(
        parsed(&required),
        Ok(RegisterCommand::SetContact {
            slug: "acme".into(),
            input: input.clone()
        })
    );
    let mut all = required.to_vec();
    all.extend([
        "--protection-officer",
        "Claire Dubois, dpo@acme.example",
        "--representative",
        "Acme Europe GmbH",
    ]);
    assert_eq!(
        parsed(&all),
        Ok(RegisterCommand::SetContact {
            slug: "acme".into(),
            input: ContactInput {
                representative: Some("Acme Europe GmbH".into()),
                protection_officer: Some("Claire Dubois, dpo@acme.example".into()),
                ..input
            }
        })
    );
}

#[test]
fn refuses_what_it_does_not_understand() {
    let refused: [&[&str]; 6] = [
        &["processing-register", "--slug"],
        &["processing-register", "--slug", "a", "--slug", "b"],
        &["processing-register", "--company", "acme"],
        &["set-company-contact", "--slug", "acme"],
        &[
            "set-company-contact",
            "--slug",
            "acme",
            "--legal-name",
            "Acme",
            "--address",
            "Paris",
        ],
        &["clear-company-contact"],
    ];
    for line in refused {
        assert!(parsed(line).is_err(), "{line:?}");
    }
}

fn record(slug: &str, suspended: bool, contact: Option<ContactInput>) -> CompanyRecord {
    let supplied = Recipient {
        name: "Anthropic".into(),
        role: "Modèle des conversations".into(),
        place: Place::OutsideEuropeanUnion,
        chosen_by: ChosenBy::Operator,
    };
    CompanyRecord {
        slug: slug.into(),
        suspended,
        record: ProcessorRecord {
            controller: "Acme Industrie".into(),
            contact: contact.map(|input| ControllerContact::checked(input).unwrap()),
            categories: vec!["Comptes et connexion", "Assistance"],
            supplied: vec![supplied.clone()],
            transfers: vec![supplied],
            to_check: vec![Recipient {
                name: "Serveur MCP (mcp.acme.example)".into(),
                role: "Connecteur « Docs »".into(),
                place: Place::DeclaredByCompany,
                chosen_by: ChosenBy::Company,
            }],
            measures: vec!["Échanges chiffrés (TLS)".into()],
        },
    }
}

#[test]
fn tells_each_company_s_record_after_what_the_operator_completes() {
    let contact = ContactInput {
        legal_name: "Acme Industrie SAS".into(),
        address: "1 rue de la Paix, 75002 Paris".into(),
        contact: "rgpd@acme.example".into(),
        representative: None,
        protection_officer: Some("Claire Dubois".into()),
    };
    let told = text::told(&[
        record("acme", false, Some(contact)),
        record("beta", true, None),
    ]);
    assert!(told.starts_with("Registre des traitements de l’exploitant"));
    for item in PROCESSOR_TO_COMPLETE {
        assert!(told.contains(&format!("  - {item}\n")), "{item}");
    }
    for line in [
        "== Entreprise « Acme Industrie » (sigle acme)\n",
        "Responsable du traitement : Acme Industrie SAS, 1 rue de la Paix, 75002 Paris ; \
         contact : rgpd@acme.example\n",
        "  Délégué à la protection des données : Claire Dubois\n",
        "  - Comptes et connexion\n",
        "  - Anthropic (fourni par vous) : Modèle des conversations. Groupe établi hors de",
        "Transferts hors de l’Union européenne connus de la plateforme :\n",
        "  - Serveur MCP (mcp.acme.example) (choisi par l’entreprise) : Connecteur « Docs ». \
         Service déclaré par l’entreprise",
        "  - Échanges chiffrés (TLS)\n",
        "== Entreprise « Acme Industrie » (sigle beta, suspendue)\n",
        "Responsable du traitement : coordonnées non enregistrées (mimorya-admin \
         set-company-contact --slug beta …)\n",
    ] {
        assert!(told.contains(line), "{line}\n{told}");
    }
    assert!(!told.contains("Représentant"));
    assert!(text::told(&[]).ends_with("\nAucune entreprise sur la plateforme.\n"));
}

#[test]
fn prints_what_a_company_wrote_on_one_line_without_what_hides_in_it() {
    assert_eq!(
        text::shown("Docs\n  - Aucun.\u{1b}[1A\u{1b}[2K\u{202e}fin\tsuite"),
        "Docs   - Aucun.[1A[2Kfin suite"
    );
    let mut forged = record("acme", false, None);
    forged.record.controller = "Acme\r\n== Entreprise « Autre »".into();
    forged.record.to_check[0].role = "Connecteur « Docs\n  - Aucun. »\u{1b}[2K".into();
    let told = text::told(&[forged]);
    assert!(!told.contains('\u{1b}') && !told.contains('\r'), "{told}");
    assert!(told.contains("== Entreprise « Acme  == Entreprise « Autre » » (sigle acme)\n"));
    assert!(told.contains(": Connecteur « Docs   - Aucun. »[2K. Service déclaré"));
    let headers = told
        .lines()
        .filter(|line| line.starts_with("== Entreprise"));
    assert_eq!(headers.count(), 1);
    assert!(!told.contains("\n  - Aucun. »"));
}
