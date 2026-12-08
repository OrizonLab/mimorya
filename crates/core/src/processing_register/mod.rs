//! The record of processing activities (RGPD art. 30, ADR-217) the platform
//! keeps for each company, its controller: what it processes on the
//! company's behalf, for what, about whom, sent to whom and kept how long,
//! with a general description of its security measures. It is drawn from
//! the company's settings each time it is asked for, never stored, so it
//! never lags behind them. The platform states what it knows; what the
//! company alone knows (its legal bases, its data protection officer, the
//! guarantees of each transfer) is listed for it to complete, but for the
//! contact details its operator recorded, shown in its stead (ADR-255). The
//! operator draws its own record as processor from it, company by company
//! (`processor.rs`, ADR-244).

mod activities;
mod controller;
mod facts;
mod measures;
mod model_recipients;
mod processor;
mod recipients;
mod retention;

#[cfg(test)]
mod tests;

pub use activities::{Activity, ActivityKind};
pub use controller::{ContactInput, ControllerContact};
pub use facts::{
    ChosenBy, ConnectorFact, ConnectorKind, DecisionUses, GatewayFact, GatewayKept, IdentityFact,
    KeptData, MailRelay, ModelService, RegisterFacts, RetentionFact,
};
pub use processor::{PROCESSOR_TO_COMPLETE, ProcessorRecord, processor_record};
pub use recipients::{Place, Recipient};

/// The register of a company.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    /// The controller: the company.
    pub controller: String,
    /// Its contact details, if its operator recorded them (ADR-244).
    pub contact: Option<ControllerContact>,
    pub activities: Vec<Activity>,
    pub measures: Vec<String>,
    /// What the company completes itself.
    pub to_complete: Vec<&'static str>,
}

pub fn register(facts: &RegisterFacts) -> Register {
    Register {
        controller: facts.company.clone(),
        contact: facts.contact.clone(),
        activities: activities::activities(facts),
        measures: measures::measures(facts),
        to_complete: measures::to_complete(facts.contact.is_some()),
    }
}
