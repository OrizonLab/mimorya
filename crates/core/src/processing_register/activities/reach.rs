//! The activities that reach out of the platform: the company's connectors
//! and the accounts its people link, its conversation gateways.

use super::{Activity, ActivityKind, COLLABORATORS};
use crate::processing_register::facts::{ConnectorFact, ConnectorKind, GatewayFact, RegisterFacts};
use crate::processing_register::{model_recipients, recipients};

/// Whether a connector is processing: enabled, or disabled and keeping
/// personal data its people linked or authorized there.
pub(super) fn processed(connector: &ConnectorFact) -> bool {
    connector.enabled || connector.kept.any()
}

/// What a disabled connector keeps, as counted, each kind until what
/// removes it (`connectors`' own durations say the same).
fn kept(connector: &ConnectorFact) -> Option<String> {
    let kept = connector.kept;
    let parts: Vec<String> = [
        (
            kept.linked_accounts,
            "compte(s) relié(s), jetons de renouvellement scellés, jusqu’à leur retrait, la \
             désactivation du compte de chacun ou la suppression du connecteur",
        ),
        (
            kept.mail_accounts,
            "compte(s) de messagerie, mots de passe scellés, jusqu’à leur retrait, la \
             désactivation du compte de chacun, le changement d’hôte d’un serveur ou la \
             suppression du connecteur",
        ),
        (
            kept.person_authorizations,
            "autorisation(s) OAuth données par chacun, jetons scellés, jusqu’à leur retrait, \
             la désactivation du compte de chacun, un renouvellement refusé (au test d’un \
             administrateur), un changement de l’adresse ou de la déclaration du serveur ou de \
             qui l’autorise, ou la suppression du connecteur",
        ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{count} {what}"))
    .collect();
    if parts.is_empty() {
        return None;
    }
    Some(format!(
        "Connecteur « {} » désactivé : aucune demande ne l’utilise ; restent stockés : {}",
        connector.name,
        parts.join(" ; ")
    ))
}

pub(super) fn connectors(facts: &RegisterFacts) -> Activity {
    let enabled: Vec<&ConnectorFact> = facts.connectors.iter().filter(|c| c.enabled).collect();
    // Without an enabled connector, nothing is read and nothing acts: no
    // service receives anything of it.
    let reading = !enabled.is_empty();
    let mut recipients = Vec::new();
    if let Some(model) = facts.runs_model.as_ref().filter(|_| reading) {
        recipients.push(model_recipients::model(
            model,
            "Modèle des conversations : contenus lus et actions préparées",
        ));
    }
    recipients.extend(enabled.iter().filter_map(|c| recipients::connector(c)));
    if reading && facts.jev && facts.decisions.actions {
        recipients.push(model_recipients::jev(
            "Service de décision : action et ses paramètres, avant qu’elle parte",
        ));
    }
    if reading && facts.jev && facts.decisions.external_contents {
        recipients.push(model_recipients::jev(
            "Service de décision : début des contenus rapportés par un outil, pour y chercher \
             des instructions",
        ));
    }
    let notes = facts
        .connectors
        .iter()
        .filter_map(|connector| match connector.kind {
            _ if !connector.enabled => kept(connector),
            ConnectorKind::Demo => Some(format!(
                "Connecteur « {} » : démonstration, données fictives ; il n’atteint aucun \
                 service extérieur",
                connector.name
            )),
            ConnectorKind::McpProcess => Some(format!(
                "Connecteur « {} » : programme installé par l’exploitant, lancé par la \
                 plateforme ; les services qu’il joint ne sont pas connus d’elle",
                connector.name
            )),
            _ => None,
        })
        .collect();
    Activity {
        kind: ActivityKind::Connectors,
        name: "Connecteurs et comptes reliés",
        purpose: "Lire dans les outils de l’entreprise et, une fois l’action validée, y écrire, \
            pour le collaborateur servi et avec ses droits.",
        subjects: vec![
            COLLABORATORS,
            "Correspondants et personnes présentes dans les outils (e-mails, agendas, fiches)",
        ],
        data: vec![
            "Contenus lus pour une demande : e-mails, rendez-vous, fiches",
            "E-mails envoyés et rendez-vous créés, tels que validés",
            "Comptes reliés : adresse, permissions accordées, jetons scellés ; mot de passe de \
             la messagerie, scellé",
            "Autorisations OAuth des serveurs MCP, jetons scellés",
        ],
        sensitive: Some(
            "Les e-mails, rendez-vous et fiches lus peuvent en contenir : la plateforme ne les y \
             cherche pas ; à encadrer par la charte d’usage de l’entreprise.",
        ),
        recipients,
        retention: vec![
            "Comptes reliés à Microsoft 365 ou Google : jusqu’à leur retrait, un \
             renouvellement refusé par le fournisseur, la suppression du connecteur ou la \
             désactivation du compte"
                .into(),
            "Comptes de messagerie : jusqu’à leur retrait, leur refus par le serveur, le \
             changement d’hôte d’un serveur, la suppression du connecteur ou la désactivation \
             du compte"
                .into(),
            "Autorisations de chacun des serveurs MCP : jusqu’à leur retrait, un \
             renouvellement refusé, un changement de l’adresse ou de la déclaration du \
             serveur ou de qui l’autorise, la suppression du connecteur ou la désactivation \
             du compte"
                .into(),
            "Autorisations de l’entreprise : jusqu’à leur retrait ou leur remplacement, un \
             renouvellement refusé, un changement de l’adresse ou de la déclaration du serveur \
             ou de qui l’autorise, ou la suppression du connecteur"
                .into(),
            "Contenus lus : avec la conversation qui les a demandés".into(),
        ],
        notes,
    }
}

/// Whether a gateway is processing: enabled, or disabled and keeping what
/// it holds of people.
pub(super) fn gateway_processed(gateway: &GatewayFact) -> bool {
    gateway.enabled || gateway.kept.any()
}

/// What a disabled gateway keeps, as counted, each kind until what removes
/// it: no message reaches it any more, so Slack is never asked again
/// whether an identity is still the person's.
fn gateway_kept(gateway: &GatewayFact) -> Option<String> {
    if gateway.enabled {
        return None;
    }
    let kept = gateway.kept;
    let parts: Vec<String> = [
        (
            kept.identities,
            "identité(s) reliée(s), jusqu’à leur retrait par chacun dans « Mon compte », la \
             désactivation du compte de chacun ou la suppression de la passerelle",
        ),
        (
            kept.threads,
            "fil(s) de conversation, avec l’identifiant de chacun chez le service, jusqu’à la \
             suppression de leur conversation, l’effacement du compte de chacun ou la \
             suppression de la passerelle",
        ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{count} {what}"))
    .collect();
    if parts.is_empty() {
        return None;
    }
    Some(format!(
        "Passerelle « {} » désactivée : aucun message n’est pris ni écrit ; restent stockés : {}",
        gateway.name,
        parts.join(" ; ")
    ))
}

pub(super) fn gateways(facts: &RegisterFacts) -> Activity {
    Activity {
        kind: ActivityKind::Gateways,
        name: "Passerelles de conversation",
        purpose: "Converser avec l’assistant et valider ses actions depuis la messagerie de \
            l’entreprise.",
        subjects: vec![COLLABORATORS],
        data: vec![
            "Identifiant de la personne chez le service et sa liaison à son compte",
            "Messages échangés avec l’assistant, boutons de validation",
        ],
        sensitive: None,
        // A disabled gateway takes and writes nothing: no service receives
        // anything of it.
        recipients: (facts.gateways.iter())
            .filter(|gateway| gateway.enabled)
            .map(|gateway| recipients::gateway(gateway.kind))
            .collect(),
        retention: vec![
            "Identités reliées : jusqu’à leur retrait, celui de la passerelle, la désactivation \
             du compte ou, dans Slack, quand Slack ne dit plus qu’elle est la personne"
                .into(),
            "Messages : avec la conversation qu’ils tiennent".into(),
            "Fils de conversation, avec l’identifiant de chacun chez le service : avec leur \
             conversation, l’effacement du compte ou le retrait de la passerelle"
                .into(),
        ],
        notes: facts.gateways.iter().filter_map(gateway_kept).collect(),
    }
}
