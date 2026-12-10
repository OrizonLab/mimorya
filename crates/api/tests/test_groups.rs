//! Every test file runs (ADR-263): Cargo builds only the test binaries
//! `Cargo.toml` names, a group of files each (`tests/groups/`) or a file of its
//! own, so a file no group names would never be built. Each file of `tests/`
//! is named once, and every name leads to a file. A test's thread names its
//! file, which the harness reads.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The paths a line `prefix"…"` names in `text`.
fn quoted_after<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix(prefix))
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn each_test_file_is_in_one_binary() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = crate_dir.join("tests");
    let manifest = read(&crate_dir.join("Cargo.toml"));
    let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for target in quoted_after(&manifest, "path = \"tests/") {
        if let Some(group) = target.strip_prefix("groups/") {
            for file in quoted_after(&read(&tests.join("groups").join(group)), "#[path = \"../") {
                if file != "support/mod.rs" {
                    named
                        .entry(file.to_owned())
                        .or_default()
                        .push(target.to_owned());
                }
            }
        } else {
            named
                .entry(target.to_owned())
                .or_default()
                .push("Cargo.toml".to_owned());
        }
    }
    let files: Vec<String> = fs::read_dir(&tests)
        .expect("tests directory")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".rs"))
        .collect();
    for file in &files {
        let by = named.get(file).map(Vec::as_slice).unwrap_or_default();
        assert_eq!(
            by.len(),
            1,
            "tests/{file} is in {} test binaries: {by:?}",
            by.len()
        );
    }
    for file in named.keys() {
        assert!(
            files.contains(file),
            "a test binary names tests/{file}, which does not exist"
        );
    }
}

/// The harness tells a test's file from its thread's name, which libtest gives
/// after the test, its file's module first (`support/fixtures.rs`): each file's
/// tests start on a database of their own by it.
#[test]
fn a_test_s_thread_names_its_file_first() {
    assert_eq!(
        std::thread::current().name(),
        Some("test_groups::a_test_s_thread_names_its_file_first")
    );
}
