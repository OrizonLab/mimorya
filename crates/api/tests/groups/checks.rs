//! The API's tests of files the repository holds and checks without a database
//! (ADR-263): one test binary for these files, each a module of it.

#[path = "../configuration_files.rs"]
mod configuration_files;
#[path = "../manual.rs"]
mod manual;
#[path = "../test_groups.rs"]
mod test_groups;
#[path = "../tool_delays.rs"]
mod tool_delays;
#[path = "../wording.rs"]
mod wording;
