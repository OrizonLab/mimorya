//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Slack (ADR-251): a message of its own in the request's thread, right
//! under the answer to a request that came to its end (ADR-245), its five
//! answers as buttons. Each button is named by its answer
//! (`time_saved_<minutes>`) and carries the request's run, its block named
//! after it (`time_saved:<run>`). The answer given is marked on its
//! button; any other may still be pressed instead. A press is read only as
//! the platform writes its buttons, and only of a button the message shows
//! as Slack holds it.

use serde_json::{Value, json};
use uuid::Uuid;

use super::press::press;
use crate::time_saved::{TIME_SAVED_QUESTION, TimeSavedAnswer};

/// How the buttons' block is named before its run.
const BLOCK_PREFIX: &str = "time_saved:";
/// How a button is named before its answer's minutes.
const ACTION_PREFIX: &str = "time_saved_";
/// What marks the answer given.
const GIVEN: &str = "✓ ";

/// A person's answer to the question, as Slack sent the button they
/// pressed: who, where, and which answer to which request.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeSavedPress {
    /// The workspace it was pressed in.
    pub team_id: String,
    /// Who pressed it (`U…`).
    pub person: String,
    /// The conversation of the message.
    pub channel: String,
    /// The question's message.
    pub message_ts: String,
    /// The thread it is in, if any.
    pub thread_ts: Option<String>,
    pub run_id: Uuid,
    pub answer: TimeSavedAnswer,
}

/// The question's message under the answer to the request `run_id`: the
/// question, then its five answers in the order offered, `given`, the
/// answer given, marked.
pub fn time_saved_blocks(run_id: Uuid, given: Option<TimeSavedAnswer>) -> Vec<Value> {
    let value = run_id.to_string();
    let buttons: Vec<Value> = (TimeSavedAnswer::ALL.iter())
        .map(|&answer| {
            let mark = if given == Some(answer) { GIVEN } else { "" };
            json!({
                "type": "button",
                "text": { "type": "plain_text", "text": format!("{mark}{}", answer.label()) },
                "action_id": format!("{ACTION_PREFIX}{}", answer.minutes()),
                "value": value,
            })
        })
        .collect();
    vec![
        json!({
            "type": "section",
            "text": { "type": "plain_text", "text": TIME_SAVED_QUESTION },
        }),
        json!({
            "type": "actions",
            "block_id": format!("{BLOCK_PREFIX}{run_id}"),
            "elements": buttons,
        }),
    ]
}

/// The answer `payload` (the JSON Slack posts, form-encoded, as `payload`)
/// tells, if it is a press of one of the question's buttons as the
/// platform writes them, shown in its message.
pub fn time_saved_press(payload: &str) -> Option<TimeSavedPress> {
    let press = press(payload)?;
    let minutes = press.action_id.strip_prefix(ACTION_PREFIX)?;
    let answer = TimeSavedAnswer::of_minutes(minutes.parse().ok()?)?;
    let run_id = Uuid::parse_str(&press.value).ok()?;
    // As the platform writes them, nothing else: no sign, no leading zero,
    // the identifier hyphenated and lowercase.
    let block = format!("{BLOCK_PREFIX}{run_id}");
    let written = answer.minutes().to_string() == minutes
        && run_id.to_string() == press.value
        && press.block_id.as_deref() == Some(block.as_str());
    // One of the buttons its message shows, as Slack holds it.
    let shown = (press.blocks.iter())
        .filter(|b| b.get("block_id").and_then(Value::as_str) == Some(block.as_str()))
        .filter_map(|b| b.get("elements")?.as_array())
        .flatten()
        .any(|e| {
            e.get("action_id").and_then(Value::as_str) == Some(press.action_id.as_str())
                && e.get("value").and_then(Value::as_str) == Some(press.value.as_str())
        });
    (written && shown).then_some(TimeSavedPress {
        team_id: press.team_id,
        person: press.person,
        channel: press.channel,
        message_ts: press.message_ts,
        thread_ts: press.thread_ts,
        run_id,
        answer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "6f1c2f6e-3b1a-4c55-9a0e-2b8f7d1e4a90";

    fn run() -> Uuid {
        Uuid::parse_str(RUN).unwrap()
    }

    /// What Slack sends when the button `action_id`, carrying `value` in
    /// the block `block_id`, is pressed in the question's message.
    fn pressed(action_id: &str, value: &str, block_id: &str) -> Value {
        json!({
            "type": "block_actions",
            "team": { "id": "T0NEOMAINT" },
            "user": { "id": "U0MARCLEF" },
            "container": {
                "type": "message",
                "channel_id": "D0MARC",
                "message_ts": "1700000001.000200",
                "thread_ts": "1700000000.000100",
            },
            "message": { "blocks": time_saved_blocks(run(), None) },
            "actions": [{ "action_id": action_id, "value": value, "block_id": block_id }],
        })
    }

    #[test]
    fn the_question_and_each_answer_as_a_button_naming_its_request() {
        let blocks = time_saved_blocks(run(), None);
        assert_eq!(blocks[0]["text"]["text"], TIME_SAVED_QUESTION);
        assert_eq!(blocks[1]["block_id"], format!("time_saved:{RUN}"));
        let buttons = blocks[1]["elements"].as_array().unwrap();
        let shown: Vec<(&str, &str)> = (buttons.iter())
            .map(|b| {
                let label = b["text"]["text"].as_str().unwrap();
                (label, b["action_id"].as_str().unwrap())
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("Non", "time_saved_0"),
                ("~5 min", "time_saved_5"),
                ("~15 min", "time_saved_15"),
                ("~30 min", "time_saved_30"),
                ("1 h ou plus", "time_saved_60"),
            ]
        );
        assert!(buttons.iter().all(|b| b["value"] == RUN));
        // Each read back as the answer it offers.
        for (button, answer) in buttons.iter().zip(TimeSavedAnswer::ALL) {
            let action = button["action_id"].as_str().unwrap();
            let press = pressed(action, RUN, &format!("time_saved:{RUN}"));
            let read = time_saved_press(&press.to_string()).unwrap();
            assert_eq!((read.run_id, read.answer), (run(), answer));
            assert_eq!(read.person, "U0MARCLEF");
            assert_eq!(read.channel, "D0MARC");
            assert_eq!(read.message_ts, "1700000001.000200");
            assert_eq!(read.thread_ts.as_deref(), Some("1700000000.000100"));
        }
    }

    #[test]
    fn the_answer_given_is_marked() {
        let blocks = time_saved_blocks(run(), Some(TimeSavedAnswer::FifteenMinutes));
        let buttons = &blocks[1]["elements"];
        assert_eq!(buttons[2]["text"]["text"], "✓ ~15 min");
        assert_eq!(buttons[2]["action_id"], "time_saved_15");
        assert_eq!(buttons[0]["text"]["text"], "Non");
        assert_eq!(buttons[4]["text"]["text"], "1 h ou plus");
    }

    #[test]
    fn only_a_button_as_the_platform_writes_it_and_its_message_shows_is_read() {
        let block = format!("time_saved:{RUN}");
        let other = Uuid::new_v4().to_string();
        for (action, value, block_id) in [
            ("time_saved_10", RUN, block.as_str()),
            ("time_saved_05", RUN, &block),
            ("time_saved_+5", RUN, &block),
            ("time_saved_-5", RUN, &block),
            ("time_saved_", RUN, &block),
            ("approval_approve", RUN, &block),
            ("time_saved_5", &RUN.to_uppercase(), &block),
            ("time_saved_5", &RUN.replace('-', ""), &block),
            ("time_saved_5", "demande", &block),
            ("time_saved_5", RUN, "time_saved:autre"),
            ("time_saved_5", RUN, "approval:x"),
            // A request its message does not show.
            ("time_saved_5", &other, &format!("time_saved:{other}")),
        ] {
            let press = pressed(action, value, block_id);
            let read = time_saved_press(&press.to_string());
            assert_eq!(read, None, "{action} {value} {block_id}");
        }
        // Its block not named: not one of the platform's.
        let mut unnamed = pressed("time_saved_5", RUN, &block);
        unnamed["actions"][0]
            .as_object_mut()
            .unwrap()
            .remove("block_id");
        assert_eq!(time_saved_press(&unnamed.to_string()), None);
        // Nor a validation's press, nor anything else.
        assert_eq!(time_saved_press("pas du JSON"), None);
    }
}
