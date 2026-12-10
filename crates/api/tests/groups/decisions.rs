//! The API's tests of the decision service (ADR-263): one test binary for these
//! files, each a module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../decision_actions.rs"]
mod decision_actions;
#[path = "../decision_engines.rs"]
mod decision_engines;
#[path = "../decision_injection.rs"]
mod decision_injection;
#[path = "../decision_injection_carried.rs"]
mod decision_injection_carried;
#[path = "../decision_injection_joined.rs"]
mod decision_injection_joined;
#[path = "../decision_memory.rs"]
mod decision_memory;
#[path = "../decision_routing.rs"]
mod decision_routing;
#[path = "../decision_settings.rs"]
mod decision_settings;
#[path = "../decision_skills.rs"]
mod decision_skills;
#[path = "../verification_model.rs"]
mod verification_model;
