//! What a manager, or whom they named to stand in for them, is written in
//! their private chat with the company's Telegram bot when requests of a
//! paused run await them (ADR-137): the words of `approver_text`, in the
//! HTML Telegram reads, or in plain text once Telegram refused it, then the
//! actions that may be validated there, each with its exact parameters,
//! whole, their buttons under the message (ADR-136).

use mimorya_core::gateways::telegram::{escaped, link, shown_actions};

use super::reply_text::Markup;
use crate::services::gateways::approver_text::{ApproverNotice, Written, approver_words};

/// The message telling of `notice`, in `markup`.
pub fn approver_notice(markup: Markup, notice: &ApproverNotice) -> String {
    let mut text = notice_words(markup, notice);
    text.push_str(&shown_actions(notice.shown, markup == Markup::Html));
    text
}

/// What the message telling of `notice` says before its actions, in
/// `markup`.
pub(super) fn notice_words(markup: Markup, notice: &ApproverNotice) -> String {
    let absent = match markup {
        Markup::Html => notice.absent.map(escaped),
        Markup::Plain => notice.absent.map(str::to_owned),
    };
    let written = Written {
        requested_for: requested_for(markup, notice.requested_for),
        absent,
        link: validations_link(markup, notice.link),
    };
    approver_words(notice, &written)
}

/// The « Validations » screen, at `url`, as a notice links it in `markup`.
pub(super) fn validations_link(markup: Markup, url: &str) -> String {
    match markup {
        Markup::Html => link(url, "ouvrir les validations"),
        Markup::Plain => url.to_owned(),
    }
}

/// Whom the agent acts for, as a notice names them in `markup`: set apart.
pub(super) fn requested_for(markup: Markup, name: &str) -> String {
    match markup {
        Markup::Html => format!("<b>{}</b>", escaped(name)),
        Markup::Plain => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use mimorya_core::gateways::ShownAction;
    use serde_json::json;
    use uuid::Uuid;

    use super::*;

    const URL: &str = "https://mimorya.example/approvals";
    const LINK: &str = "<a href=\"https://mimorya.example/approvals\">ouvrir les validations</a>";

    fn notice<'a>(shown: &'a [ShownAction<'a>], in_application: usize) -> ApproverNotice<'a> {
        ApproverNotice {
            requested_for: "Nadia <Benali>",
            absent: None,
            shown,
            in_application,
            link: URL,
        }
    }

    #[test]
    fn an_action_validated_in_telegram_is_shown_with_its_exact_parameters() {
        let parameters = json!({ "intervention": "<INT-2052>" });
        let action = ShownAction {
            reason: "Action modifiant des données",
            approval_id: Uuid::new_v4(),
            summary: "Planifier INT-2052",
            risk: "write",
            parameters: &parameters,
        };
        let shown = [action];
        let text = approver_notice(Markup::Html, &notice(&shown, 0));
        assert!(
            text.starts_with(&format!(
                "<b>Nadia &lt;Benali&gt;</b> : l’assistant attend votre validation pour une action. \
                 Vous pouvez la valider ou la refuser ci-dessous, après en avoir lu les \
                 paramètres exacts, ou dans l’application ({LINK})."
            )),
            "{text}"
        );
        assert!(!text.contains("D’autres"), "{text}");
        assert!(
            text.contains("<b>Action à valider :</b> Planifier INT-2052"),
            "{text}"
        );
        assert!(text.contains("&lt;INT-2052&gt;"), "{text}");
        // In plain text, as written, with the address itself.
        let plain = approver_notice(Markup::Plain, &notice(&shown, 0));
        assert!(
            plain.starts_with("Nadia <Benali> : l’assistant attend votre validation"),
            "{plain}"
        );
        assert!(plain.contains(&format!("({URL})")), "{plain}");
        assert!(plain.contains("<INT-2052>"), "{plain}");
    }

    #[test]
    fn the_others_and_an_absence_are_said() {
        let parameters = json!({});
        let action = ShownAction {
            reason: "Action modifiant des données",
            approval_id: Uuid::new_v4(),
            summary: "Planifier",
            risk: "write",
            parameters: &parameters,
        };
        let shown = [action, action];
        let mut told = notice(&shown, 1);
        told.absent = Some("Marc <Lefèvre>");
        let text = approver_notice(Markup::Html, &told);
        assert!(
            text.contains("pour 3 actions, en l’absence de Marc &lt;Lefèvre&gt;."),
            "{text}"
        );
        assert!(
            text.contains("Vous pouvez les valider ou les refuser"),
            "{text}"
        );
        assert!(
            text.contains("). D’autres sont à valider dans l’application.\n\n<b>Action 1"),
            "{text}"
        );
    }

    #[test]
    fn actions_validated_in_the_application_are_said_without_their_parameters() {
        let one = approver_notice(Markup::Html, &notice(&[], 1));
        assert_eq!(
            one,
            format!(
                "<b>Nadia &lt;Benali&gt;</b> : l’assistant attend votre validation pour une action. \
                 Elle se valide dans l’application, qui en montre les paramètres exacts : {LINK}."
            )
        );
        let two = approver_notice(Markup::Plain, &notice(&[], 2));
        assert_eq!(
            two,
            format!(
                "Nadia <Benali> : l’assistant attend votre validation pour 2 actions. Elles se \
                 valident dans l’application, qui en montre les paramètres exacts : {URL}."
            )
        );
    }
}
