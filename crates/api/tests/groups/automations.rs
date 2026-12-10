//! The API's tests of missions, scheduled tasks and triggers (ADR-263): one
//! test binary for these files, each a module of it, its tests starting on a
//! database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../inbound_hook_deliveries.rs"]
mod inbound_hook_deliveries;
#[path = "../inbound_hook_notices.rs"]
mod inbound_hook_notices;
#[path = "../inbound_hook_permission.rs"]
mod inbound_hook_permission;
#[path = "../inbound_hook_refusals.rs"]
mod inbound_hook_refusals;
#[path = "../inbound_hooks.rs"]
mod inbound_hooks;
#[path = "../mission_access.rs"]
mod mission_access;
#[path = "../mission_end_notices.rs"]
mod mission_end_notices;
#[path = "../mission_settings.rs"]
mod mission_settings;
#[path = "../mission_stage_notices.rs"]
mod mission_stage_notices;
#[path = "../mission_stop.rs"]
mod mission_stop;
#[path = "../missions.rs"]
mod missions;
#[path = "../scheduled_run_notice_catch_up.rs"]
mod scheduled_run_notice_catch_up;
#[path = "../scheduled_run_notices.rs"]
mod scheduled_run_notices;
#[path = "../scheduled_task_firing.rs"]
mod scheduled_task_firing;
#[path = "../scheduled_task_holds.rs"]
mod scheduled_task_holds;
#[path = "../scheduled_task_passes.rs"]
mod scheduled_task_passes;
#[path = "../scheduled_tasks.rs"]
mod scheduled_tasks;
