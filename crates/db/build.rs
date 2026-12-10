//! Rebuilds the crate when a migration is added or changed: `sqlx::migrate!`
//! embeds the SQL files at build time, and Cargo does not track them otherwise.
//!
//! With the `testing` feature, also gives the tests' template database its
//! key (`src/testing/template.rs`, ADR-263): a hash of what a database seeded
//! for a test is made of, the migrations, this crate's sources and the core's,
//! so that the template is made again as soon as one of them changes.

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// What the template is made of.
const SOURCES: [&str; 3] = ["migrations", "src", "../core/src"];

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    if std::env::var_os("CARGO_FEATURE_TESTING").is_none() {
        return;
    }
    let mut files = Vec::new();
    for source in SOURCES {
        println!("cargo:rerun-if-changed={source}");
        collect(Path::new(source), &mut files);
    }
    files.sort();
    let mut hasher = DefaultHasher::new();
    for file in &files {
        file.hash(&mut hasher);
        fs::read(file)
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
            .hash(&mut hasher);
    }
    println!(
        "cargo:rustc-env=MIMORYA_TEST_TEMPLATE_KEY={:016x}",
        hasher.finish()
    );
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|error| panic!("{}: {error}", dir.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
            .path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}
