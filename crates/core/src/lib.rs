//! Pure domain of the platform: authorization (scoped RBAC + ABAC), the
//! organisation tree, autonomy levels, the tool contract, memory visibility
//! rules and the fictional demo company. No I/O.

pub mod account_erasure;
pub mod account_links;
pub mod accounts;
pub mod administration;
pub mod approval_routing;
pub mod attachments;
pub mod authz;
pub mod autonomy;
pub mod brand;
pub mod collaborator_attributes;
pub mod conversation_summary;
pub mod custom_roles;
pub mod demo;
pub mod documents;
pub mod error;
pub mod gateways;
pub mod getting_started;
pub mod identity_providers;
pub mod knowledge_shares;
pub mod manual;
pub mod memory;
pub mod model_supply;
pub mod plain_text;
pub mod policy_rules;
pub mod processing_register;
pub mod provisioning;
pub mod retention;
pub mod roles;
pub mod schedule;
pub mod scim;
pub mod second_factor;
pub mod skill_catalog;
pub mod skill_eval_cases;
pub mod skill_evaluations;
pub mod skill_proposals;
pub mod skill_quality;
pub mod skill_rules;
pub mod time_saved;
pub mod time_zone;
pub mod tools;
pub mod value_report;
pub mod working_days;

pub use error::{DomainError, ErrorCode, UnknownReference};
