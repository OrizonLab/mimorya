//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Telegram (ADR-251): its five answers as buttons under the bot's answer
//! to a request that came to its end (ADR-245). What a button carries
//! names the answer and the request (`t:`, its minutes, `:`, the run's
//! identifier: 41 bytes at most, within Telegram's 64). The answer given
//! is marked on its button; any other may still be pressed instead.

use serde_json::{Value, json};
use uuid::Uuid;

use crate::time_saved::TimeSavedAnswer;

/// What an answer's button carries before its minutes.
const PREFIX: &str = "t:";
/// What marks the answer given.
const GIVEN: &str = "✓ ";

/// A person's answer to the question, as the button they pressed carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSavedChoice {
    pub run_id: Uuid,
    pub answer: TimeSavedAnswer,
}

/// The answer what a button carries tells, if it is one of the question's,
/// as the platform writes them.
pub fn time_saved_choice(data: &str) -> Option<TimeSavedChoice> {
    let (minutes, run) = data.strip_prefix(PREFIX)?.split_once(':')?;
    let answer = TimeSavedAnswer::of_minutes(minutes.parse().ok()?)?;
    let run_id = Uuid::parse_str(run).ok()?;
    // As the platform writes them, nothing else: no sign, no leading zero,
    // the identifier hyphenated and lowercase.
    let written = answer.minutes().to_string() == minutes && run_id.to_string() == run;
    written.then_some(TimeSavedChoice { run_id, answer })
}

/// The buttons under the answer to the request `run_id`, in the order
/// offered, on two rows a phone shows whole; `given`, the answer given,
/// marked.
pub fn time_saved_keyboard(run_id: Uuid, given: Option<TimeSavedAnswer>) -> Value {
    let button = |answer: TimeSavedAnswer| {
        let mark = if given == Some(answer) { GIVEN } else { "" };
        json!({
            "text": format!("{mark}{}", answer.label()),
            "callback_data": format!("{PREFIX}{}:{run_id}", answer.minutes()),
        })
    };
    let [no, five, fifteen, thirty, hour] = TimeSavedAnswer::ALL.map(button);
    json!({ "inline_keyboard": [[no, five, fifteen], [thirty, hour]] })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "6f1c2f6e-3b1a-4c55-9a0e-2b8f7d1e4a90";

    #[test]
    fn each_answer_is_a_button_naming_its_request() {
        let run = Uuid::parse_str(RUN).unwrap();
        let keyboard = time_saved_keyboard(run, None);
        let rows = keyboard["inline_keyboard"].as_array().unwrap();
        let buttons: Vec<(&str, &str)> = (rows.iter())
            .flat_map(|row| row.as_array().unwrap())
            .map(|b| {
                let text = b["text"].as_str().unwrap();
                (text, b["callback_data"].as_str().unwrap())
            })
            .collect();
        assert_eq!(
            buttons,
            [
                ("Non", format!("t:0:{RUN}").as_str()),
                ("~5 min", format!("t:5:{RUN}").as_str()),
                ("~15 min", format!("t:15:{RUN}").as_str()),
                ("~30 min", format!("t:30:{RUN}").as_str()),
                ("1 h ou plus", format!("t:60:{RUN}").as_str()),
            ]
        );
        assert_eq!(rows.len(), 2);
        // Within what Telegram lets a button carry: 41 bytes at most.
        let longest = buttons.iter().map(|(_, data)| data.len()).max();
        assert_eq!(longest, Some(41));
        // Each read back as the answer it offers.
        for ((_, data), answer) in buttons.iter().zip(TimeSavedAnswer::ALL) {
            let choice = time_saved_choice(data);
            assert_eq!(
                choice,
                Some(TimeSavedChoice {
                    run_id: run,
                    answer
                })
            );
        }
    }

    #[test]
    fn the_answer_given_is_marked() {
        let run = Uuid::parse_str(RUN).unwrap();
        let keyboard = time_saved_keyboard(run, Some(TimeSavedAnswer::FifteenMinutes));
        let rows = &keyboard["inline_keyboard"];
        assert_eq!(rows[0][2]["text"], "✓ ~15 min");
        assert_eq!(rows[0][2]["callback_data"], format!("t:15:{RUN}"));
        assert_eq!(rows[0][0]["text"], "Non");
        assert_eq!(rows[1][1]["text"], "1 h ou plus");
    }

    #[test]
    fn only_a_button_as_the_platform_writes_it_is_read() {
        let upper = RUN.to_uppercase();
        for data in [
            String::new(),
            format!("t:{RUN}"),
            format!("t:10:{RUN}"),
            format!("t:-5:{RUN}"),
            format!("t:+5:{RUN}"),
            format!("t:05:{RUN}"),
            format!("t:5:{upper}"),
            format!("t:5:{}", RUN.replace('-', "")),
            format!("t:5:{RUN}:"),
            format!("T:5:{RUN}"),
            format!("v:{RUN}"),
            "t:5:demande".to_owned(),
        ] {
            assert_eq!(time_saved_choice(&data), None, "{data}");
        }
    }
}
