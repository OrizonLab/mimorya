//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Teams (ADR-251): a message of its own right under the answer to a
//! request that came to its end (ADR-245), the question its text, its five
//! answers as the buttons of a card. Each button carries the answer's
//! minutes and the request's run, as the platform writes them
//! (`mimorya: "t"`); the answer given is marked on its button, any other
//! may still be pressed instead. Teams sends back what the button carries
//! and the card it was pressed on, not what the card showed: the platform
//! keeps which request each question's card is of, so that a button counts
//! only on the card of the request it names.

use serde_json::{Value, json};
use uuid::Uuid;

use super::card::KEY;
use crate::gateways::TimeSavedChoice;
use crate::time_saved::TimeSavedAnswer;

/// What a button of the question carries as its kind.
const KIND: &str = "t";
/// What marks the answer given.
const GIVEN: &str = "✓ ";

/// The card under the question to the request `run_id`: its five answers
/// as buttons, in the order offered, `given`, the answer given, marked.
pub fn time_saved_card(run_id: Uuid, given: Option<TimeSavedAnswer>) -> Value {
    let run = run_id.to_string();
    let buttons: Vec<Value> = (TimeSavedAnswer::ALL.iter())
        .map(|&answer| {
            let mark = if given == Some(answer) { GIVEN } else { "" };
            json!({
                "type": "Action.Submit",
                "title": format!("{mark}{}", answer.label()),
                "data": { KEY: KIND, "minutes": answer.minutes().to_string(), "run": run },
            })
        })
        .collect();
    json!({
        "type": "AdaptiveCard",
        "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
        "version": "1.4",
        "body": [{ "type": "ActionSet", "actions": buttons }],
    })
}

/// The answer a pressed button carries, if `value` is one of the
/// question's, as the platform writes them.
pub fn time_saved_choice(value: &Value) -> Option<TimeSavedChoice> {
    if value.get(KEY)?.as_str()? != KIND {
        return None;
    }
    let minutes = value.get("minutes")?.as_str()?;
    let run = value.get("run")?.as_str()?;
    TimeSavedChoice::written(minutes, run)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateways::teams::card_choice;

    const RUN: &str = "6f1c2f6e-3b1a-4c55-9a0e-2b8f7d1e4a90";

    fn run() -> Uuid {
        Uuid::parse_str(RUN).unwrap()
    }

    fn buttons(card: &Value) -> Vec<Value> {
        card["body"][0]["actions"].as_array().unwrap().clone()
    }

    #[test]
    fn each_answer_is_a_button_naming_its_request() {
        let card = time_saved_card(run(), None);
        assert_eq!(card["type"], "AdaptiveCard");
        let buttons = buttons(&card);
        let titles: Vec<&str> = buttons
            .iter()
            .map(|b| b["title"].as_str().unwrap())
            .collect();
        assert_eq!(
            titles,
            ["Non", "~5 min", "~15 min", "~30 min", "1 h ou plus"]
        );
        // Each read back as the answer it offers, never as a validation.
        for (button, answer) in buttons.iter().zip(TimeSavedAnswer::ALL) {
            assert_eq!(button["type"], "Action.Submit");
            let data = &button["data"];
            let read = time_saved_choice(data);
            assert_eq!(
                read,
                Some(TimeSavedChoice {
                    run_id: run(),
                    answer
                })
            );
            assert_eq!(card_choice(data), None);
        }
    }

    #[test]
    fn the_answer_given_is_marked() {
        let card = time_saved_card(run(), Some(TimeSavedAnswer::ThirtyMinutes));
        let buttons = buttons(&card);
        assert_eq!(buttons[3]["title"], "✓ ~30 min");
        assert_eq!(buttons[0]["title"], "Non");
        assert_eq!(buttons[2]["title"], "~15 min");
    }

    #[test]
    fn only_a_button_as_the_platform_writes_it_is_read() {
        for value in [
            json!({ "mimorya": "t", "minutes": "10", "run": RUN }),
            json!({ "mimorya": "t", "minutes": "05", "run": RUN }),
            json!({ "mimorya": "t", "minutes": 5, "run": RUN }),
            json!({ "mimorya": "t", "minutes": "5", "run": RUN.to_uppercase() }),
            json!({ "mimorya": "t", "minutes": "5", "run": RUN.replace('-', "") }),
            json!({ "mimorya": "t", "minutes": "5" }),
            json!({ "mimorya": "t", "run": RUN }),
            json!({ "mimorya": "v", "minutes": "5", "run": RUN }),
            json!({ "minutes": "5", "run": RUN }),
            json!("t:5"),
        ] {
            assert_eq!(time_saved_choice(&value), None, "{value}");
        }
        // A validation's button is not an answer.
        let validation = json!({ "mimorya": "v", "approval": RUN });
        assert_eq!(time_saved_choice(&validation), None);
    }
}
