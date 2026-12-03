//! A company's gateways in its register (ADR-242): a disabled one takes and
//! writes nothing, so no service receives anything of it, but the
//! identities people linked there stay stored, noted for it as counted,
//! never who; one keeping none is left out.

use super::{activity, bare, gateway, names};
use crate::gateways::GatewayKind;
use crate::processing_register::*;

fn has_gateways(register: &Register) -> bool {
    (register.activities.iter()).any(|a| a.kind == ActivityKind::Gateways)
}

#[test]
fn a_disabled_gateway_is_noted_for_the_identities_it_keeps() {
    let mut facts = bare();
    // Disabled, keeping no one's identity, whatever its service: no
    // activity.
    facts.gateways = [
        GatewayKind::Slack,
        GatewayKind::Telegram,
        GatewayKind::Teams,
    ]
    .into_iter()
    .map(|kind| gateway(kind, "Désactivée", false, 0))
    .collect();
    assert!(!has_gateways(&register(&facts)));

    // Keeping identities: the activity, no recipient, a note of how many,
    // until what removes them; Slack never asked again whether they are
    // still the person's.
    facts.gateways = vec![
        gateway(GatewayKind::Slack, "Slack Néo", false, 3),
        gateway(GatewayKind::Telegram, "Bot Néo", false, 0),
        gateway(GatewayKind::Teams, "Teams Néo", false, 1),
    ];
    let register = register(&facts);
    let gateways = activity(&register, ActivityKind::Gateways);
    assert!(gateways.recipients.is_empty(), "{:?}", gateways.recipients);
    assert_eq!(
        gateways.notes,
        [
            "Passerelle « Slack Néo » désactivée : aucun message n’est pris ni écrit ; restent \
             stockées : 3 identité(s) reliée(s), jusqu’à leur retrait par chacun dans « Mon \
             compte », la suppression de la passerelle ou la désactivation du compte de chacun",
            "Passerelle « Teams Néo » désactivée : aucun message n’est pris ni écrit ; restent \
             stockées : 1 identité(s) reliée(s), jusqu’à leur retrait par chacun dans « Mon \
             compte », la suppression de la passerelle ou la désactivation du compte de chacun",
        ]
    );
    // Its durations, those of any gateway.
    assert!(gateways.retention[0].contains("celui de la passerelle"));
}

#[test]
fn beside_an_enabled_gateway_only_it_receives() {
    let mut facts = bare();
    facts.gateways = vec![
        gateway(GatewayKind::Slack, "Ancien Slack", false, 2),
        gateway(GatewayKind::Telegram, "Bot Néo", true, 0),
        gateway(GatewayKind::Teams, "Teams sans personne", false, 0),
    ];
    let register = register(&facts);
    let gateways = activity(&register, ActivityKind::Gateways);
    assert_eq!(names(gateways), ["Telegram"]);
    assert_eq!(gateways.notes.len(), 1);
    assert!(gateways.notes[0].starts_with("Passerelle « Ancien Slack » désactivée"));
    assert!(gateways.notes[0].contains("2 identité(s) reliée(s)"));
}
