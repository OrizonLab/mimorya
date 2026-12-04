//! A company's gateways in its register (ADR-242): a disabled one takes and
//! writes nothing, so no service receives anything of it, but what it holds
//! of people stays stored (the identities linked there, the threads their
//! conversations were held in), noted for it as counted, never who; one
//! keeping nothing is left out.

use super::{activity, bare, gateway, names};
use crate::gateways::GatewayKind;
use crate::processing_register::*;

fn has_gateways(register: &Register) -> bool {
    (register.activities.iter()).any(|a| a.kind == ActivityKind::Gateways)
}

const IDENTITIES: &str = "identité(s) reliée(s), jusqu’à leur retrait par chacun dans « Mon \
     compte », la désactivation du compte de chacun ou la suppression de la passerelle";
const THREADS: &str = "fil(s) de conversation, avec l’identifiant de chacun chez le service, \
     jusqu’à la suppression de leur conversation, l’effacement du compte de chacun ou la \
     suppression de la passerelle";

#[test]
fn a_disabled_gateway_is_noted_for_what_it_keeps_of_people() {
    let mut facts = bare();
    // Disabled, keeping nothing of anyone, whatever its service: no
    // activity.
    facts.gateways = [
        GatewayKind::Slack,
        GatewayKind::Telegram,
        GatewayKind::Teams,
    ]
    .into_iter()
    .map(|kind| gateway(kind, "Désactivée", false, (0, 0)))
    .collect();
    assert!(!has_gateways(&register(&facts)));

    // Keeping identities, threads or both: the activity, no recipient, a
    // note of how many of each, until what removes them; Slack never asked
    // again whether they are still the person's.
    facts.gateways = vec![
        gateway(GatewayKind::Slack, "Slack Néo", false, (3, 2)),
        gateway(GatewayKind::Telegram, "Bot Néo", false, (0, 0)),
        gateway(GatewayKind::Teams, "Teams Néo", false, (1, 0)),
    ];
    let register = register(&facts);
    let gateways = activity(&register, ActivityKind::Gateways);
    assert!(gateways.recipients.is_empty(), "{:?}", gateways.recipients);
    let head = |name: &str| {
        format!(
            "Passerelle « {name} » désactivée : aucun message n’est pris ni écrit ; restent stockés : "
        )
    };
    assert_eq!(
        gateways.notes,
        [
            format!("{}3 {IDENTITIES} ; 2 {THREADS}", head("Slack Néo")),
            format!("{}1 {IDENTITIES}", head("Teams Néo")),
        ]
    );
    // Its durations, those of any gateway.
    assert!(gateways.retention[0].contains("celui de la passerelle"));

    // Its identities all removed, its threads stay until their conversation
    // goes: still noted.
    facts.gateways = vec![gateway(GatewayKind::Telegram, "Bot Néo", false, (0, 1))];
    let threads = crate::processing_register::register(&facts);
    let gateways = activity(&threads, ActivityKind::Gateways);
    assert_eq!(gateways.notes, [format!("{}1 {THREADS}", head("Bot Néo"))]);
}

#[test]
fn beside_an_enabled_gateway_only_it_receives() {
    let mut facts = bare();
    facts.gateways = vec![
        gateway(GatewayKind::Slack, "Ancien Slack", false, (2, 0)),
        gateway(GatewayKind::Telegram, "Bot Néo", true, (0, 0)),
        gateway(GatewayKind::Teams, "Teams sans personne", false, (0, 0)),
    ];
    let register = register(&facts);
    let gateways = activity(&register, ActivityKind::Gateways);
    assert_eq!(names(gateways), ["Telegram"]);
    assert_eq!(gateways.notes.len(), 1);
    assert!(gateways.notes[0].starts_with("Passerelle « Ancien Slack » désactivée"));
    assert!(gateways.notes[0].contains("2 identité(s) reliée(s)"));
}
