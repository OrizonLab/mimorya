//! A person's answer to « Cette réponse vous a-t-elle fait gagner du temps ? »
//! given by a button pressed in a messaging service (ADR-251): the answer
//! and the request it is to, read back from what a button carries in
//! Telegram and in Teams only as the platform writes it.

use uuid::Uuid;

use crate::time_saved::TimeSavedAnswer;

/// A person's answer to the question, as the button they pressed carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSavedChoice {
    pub run_id: Uuid,
    pub answer: TimeSavedAnswer,
}

impl TimeSavedChoice {
    /// The answer of `minutes` to the request `run`, if both are written as
    /// the platform writes them, nothing else: no sign, no leading zero, an
    /// answer offered, the identifier hyphenated and lowercase.
    pub fn written(minutes: &str, run: &str) -> Option<Self> {
        let answer = TimeSavedAnswer::of_minutes(minutes.parse().ok()?)?;
        let run_id = Uuid::parse_str(run).ok()?;
        let written = answer.minutes().to_string() == minutes && run_id.to_string() == run;
        written.then_some(Self { run_id, answer })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "6f1c2f6e-3b1a-4c55-9a0e-2b8f7d1e4a90";

    #[test]
    fn only_an_answer_offered_and_a_run_as_the_platform_writes_them_are_read() {
        let run = Uuid::parse_str(RUN).unwrap();
        for answer in TimeSavedAnswer::ALL {
            let minutes = answer.minutes().to_string();
            let read = TimeSavedChoice::written(&minutes, RUN);
            assert_eq!(
                read,
                Some(TimeSavedChoice {
                    run_id: run,
                    answer
                })
            );
        }
        for (minutes, run) in [
            ("10", RUN),
            ("05", RUN),
            ("+5", RUN),
            ("-5", RUN),
            ("", RUN),
            ("5 ", RUN),
            ("5", &RUN.to_uppercase()),
            ("5", &RUN.replace('-', "")),
            ("5", "demande"),
        ] {
            assert_eq!(
                TimeSavedChoice::written(minutes, run),
                None,
                "{minutes} {run}"
            );
        }
    }
}
