//! The API's tests of runs and conversations (ADR-263): one test binary for
//! these files, each a module of it, its tests starting on a database of their
//! own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../conversation_runs.rs"]
mod conversation_runs;
#[path = "../conversation_summaries.rs"]
mod conversation_summaries;
#[path = "../conversation_summary_catch_up.rs"]
mod conversation_summary_catch_up;
#[path = "../conversation_summary_erased.rs"]
mod conversation_summary_erased;
#[path = "../conversation_summary_limits.rs"]
mod conversation_summary_limits;
#[path = "../lesson_capture.rs"]
mod lesson_capture;
#[path = "../run_access.rs"]
mod run_access;
#[path = "../run_event_relay.rs"]
mod run_event_relay;
#[path = "../run_event_relay_faults.rs"]
mod run_event_relay_faults;
#[path = "../run_lease_fence.rs"]
mod run_lease_fence;
#[path = "../run_lease_takeover.rs"]
mod run_lease_takeover;
#[path = "../run_leases.rs"]
mod run_leases;
#[path = "../run_queue.rs"]
mod run_queue;
#[path = "../run_queue_access.rs"]
mod run_queue_access;
#[path = "../run_recovery.rs"]
mod run_recovery;
#[path = "../run_recovery_guards.rs"]
mod run_recovery_guards;
#[path = "../stale_runs.rs"]
mod stale_runs;
#[path = "../sub_agents.rs"]
mod sub_agents;
