//! The conversations' welcome (ADR-236): the requests the company's active
//! skills from the catalogue cover, offered before the first message.

use serde::Serialize;
use ts_rs::TS;

/// `GET /welcome`.
#[derive(Debug, Serialize, TS)]
pub struct Welcome {
    /// Those of the company's active skills added from the catalogue, in
    /// the catalogue's order, `WELCOME_SUGGESTIONS` at most; none when the
    /// agent may not read the skills for the person on the web.
    pub suggestions: Vec<WelcomeSuggestion>,
}

/// A request a skill covers, as a person would make it.
#[derive(Debug, Serialize, TS)]
pub struct WelcomeSuggestion {
    /// The skill's name.
    pub skill: String,
    pub text: String,
}
