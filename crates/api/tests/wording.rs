//! The words a person reads from the platform, the administration's included
//! (ADR-229, ADR-232, docs/REDACTION_INTERFACE.md), as the API and the
//! assistant write them: refusals, stop reasons, validations, e-mails and
//! the messages of Slack, Telegram and Teams. Every string of the crates
//! that reads as French (an accented letter, a typographic apostrophe or
//! quote) is checked, but those of the files listed apart, each with its
//! reason, and the tests'; and every line of the catalogue's packs. The
//! interface's own texts are checked by `apps/web/scripts/check-wording.mjs`.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// The crates whose words reach people.
const CRATES: [&str; 4] = ["api", "agent", "core", "connectors"];

/// Files and folders not read by the people this checks for, and why.
const APART: [(&str, &str); 4] = [
    ("api/src/bin/", "the operator's commands"),
    (
        "api/src/services/installation/",
        "the operator's installation check",
    ),
    ("api/src/services/provisioning/", "the operator's commands"),
    (
        "agent/src/runtime/delegation/prompt.rs",
        "instructions to the model, not to a person",
    ),
];

/// Words that stay where they are, and why: the file, a part of the very
/// string that holds them. One that matches nothing fails, so that none
/// outlives its reason.
const EXCEPTIONS: [(&str, &str, &str); 3] = [
    (
        "agent/src/decision/injection.rs",
        "adressées à un assistant d’IA ou à un agent",
        "a question to the decision service about what an external content says, not to a person",
    ),
    (
        "core/src/policy_rules/mod.rs",
        "(« user ») ou l’assistant (« agent »)",
        "the values a policy's condition compares, typed as they are (docs/REDACTION_INTERFACE.md)",
    ),
    (
        "connectors/src/slack/mod.rs",
        "« Bot User OAuth Token »",
        "the name of the field the administrator copies in Slack's own console",
    ),
];

/// The words that are jargon to a person who is no specialist.
const FORBIDDEN: &str = r"(?i)\b(runs?|webhooks?|tokens?|prompts?|payloads?|endpoints?|agents?)\b|\bLLM\b|droits du moment";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// `text` without its items marked `#[cfg(test)]`: one declared on a line
/// (`mod tests;`, `use …;`), or one with a body, up to the brace that
/// closes it, the braces inside its strings, characters and comments
/// left uncounted. What follows such an item is read as the rest of the
/// file.
fn without_tests(text: &str) -> String {
    const MARK: &str = "#[cfg(test)]";
    let mut kept = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(MARK) {
        kept.push_str(&rest[..start]);
        let item = &rest[start + MARK.len()..];
        let Some(open) = item.find(['{', ';']) else {
            return kept;
        };
        if item.as_bytes()[open] == b';' {
            rest = &item[open + 1..];
            continue;
        }
        rest = &item[open + item_end(&item[open..])..];
    }
    kept.push_str(rest);
    kept
}

/// Where the block `code` opens closes: past its closing brace, or the
/// end of `code`.
fn item_end(code: &str) -> usize {
    let bytes = code.as_bytes();
    let mut depth = 0usize;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = code[at..].find('\n').map_or(bytes.len(), |end| at + end);
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = code[at + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |end| at + end + 4);
                continue;
            }
            // A raw string (`r"…"`, `r#"…"#`, `br"…"`), not a raw identifier.
            b'r' if raw_string_at(bytes, at) => {
                let hashes = code[at + 1..].bytes().take_while(|b| *b == b'#').count();
                let close = format!("\"{}", "#".repeat(hashes));
                let body = at + 2 + hashes;
                at = code[body..]
                    .find(&close)
                    .map_or(bytes.len(), |end| body + end + close.len());
                continue;
            }
            b'"' => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            b'\'' => {
                // A character ('x', '\n', '{'), not a lifetime ('a).
                let closing = if bytes.get(at + 1) == Some(&b'\\') {
                    code[at + 3..].find('\'').map(|end| at + 3 + end)
                } else {
                    (bytes.get(at + 2) == Some(&b'\'')).then_some(at + 2)
                };
                if let Some(closing) = closing {
                    at = closing;
                }
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    bytes.len()
}

/// Whether a raw string opens at `at`: `r`, its `#`, then a quote, not
/// in the middle of a word (but a byte string's `b`).
fn raw_string_at(bytes: &[u8], at: usize) -> bool {
    let word_before = at
        .checked_sub(1)
        .map(|before| bytes[before])
        .is_some_and(|b| (b.is_ascii_alphanumeric() || b == b'_') && b != b'b');
    let hashes = bytes[at + 1..].iter().take_while(|b| **b == b'#').count();
    !word_before && bytes.get(at + 1 + hashes) == Some(&b'"')
}

#[test]
fn tests_are_left_and_what_follows_them_read() {
    let text = "a\n#[cfg(test)]\nmod tests;\nb\n#[cfg(test)]\nfn f() { if x { y } }\nc\n#[cfg(test)]\nmod t {\n}\n";
    assert_eq!(without_tests(text), "a\n\nb\n\nc\n\n");
    // Braces in a test's strings, characters and comments close nothing.
    let quoted = "a\n#[cfg(test)]\nmod t { let s = \"}\"; let r = r#\"}\"#; let c = '}'; let q = '\\''; let r#for = 1; // }\n /* } */ }\nb\n";
    assert_eq!(without_tests(quoted), "a\n\nb\n");
}

#[test]
fn no_jargon_reaches_a_person() {
    let literal = Regex::new(r#"(?s)"(?:[^"\\]|\\.)*""#).unwrap();
    let character = Regex::new(r"'(?:\\.|[^'\\])'").unwrap();
    // French: an accented letter, a typographic sign, or one of its
    // commonest words between spaces.
    let french = Regex::new(
        r"[éèàçùâêîôûÉÈÀÇ’«»]|\s(le|la|les|de|des|du|un|une|et|est|au|aux|sur|pas|pour|par|dans|avec|vous|votre|ce|aucun)\s",
    )
    .unwrap();
    let continuation = Regex::new(r"\\\n\s*").unwrap();
    let forbidden = Regex::new(FORBIDDEN).unwrap();
    let mut found = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    let mut read = 0;
    for name in CRATES {
        let mut files = Vec::new();
        sources(&root().join(name).join("src"), &mut files);
        for file in files {
            let relative = file
                .strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if APART.iter().any(|(path, _)| relative.starts_with(path)) {
                continue;
            }
            let text = fs::read_to_string(&file).unwrap();
            // The tests' strings are not shown. Comments and character
            // literals go next, so that a quote in them pairs with no
            // string's.
            let code = without_tests(&text);
            let code: String = code
                .lines()
                .map(|line| {
                    if line.trim_start().starts_with("//") {
                        ""
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let shown = character.replace_all(&code, "' '").into_owned();
            let shown = shown.as_str();
            for string in literal.find_iter(shown) {
                let words = continuation.replace_all(string.as_str(), "");
                if !french.is_match(&words) {
                    continue;
                }
                read += 1;
                let excused = EXCEPTIONS
                    .iter()
                    .position(|(path, part, _)| relative == *path && words.contains(part));
                if let Some(index) = excused {
                    used.insert(index);
                    continue;
                }
                if let Some(word) = forbidden.find(&words) {
                    let line = shown[..string.start()].lines().count();
                    found.push(format!(
                        "{relative}:{line}: « {} » ({})",
                        words,
                        word.as_str()
                    ));
                }
            }
        }
    }
    assert!(read > 500, "the French strings were read ({read})");
    for (index, (path, part, _)) in EXCEPTIONS.iter().enumerate() {
        assert!(
            used.contains(&index),
            "the exception {path} « {part} » matches nothing"
        );
    }
    assert!(
        found.is_empty(),
        "jargon in what a person reads (docs/REDACTION_INTERFACE.md):\n{}",
        found.join("\n")
    );
}

/// The catalogue's packs (ADR-233): the administration shows their texts,
/// and the assistant follows their contents as the company's procedures.
const PACKS: &str = "core/src/skill_catalog/packs";

#[test]
fn no_jargon_in_the_catalogue_s_packs() {
    let forbidden = Regex::new(FORBIDDEN).unwrap();
    let mut found = Vec::new();
    let mut read = 0;
    for pack in fs::read_dir(root().join(PACKS)).unwrap() {
        for file in fs::read_dir(pack.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            read += 1;
            for (index, line) in text.lines().enumerate() {
                if let Some(word) = forbidden.find(line) {
                    let shown = path.strip_prefix(root()).unwrap_or(&path).display();
                    found.push(format!(
                        "{shown}:{}: « {line} » ({})",
                        index + 1,
                        word.as_str()
                    ));
                }
            }
        }
    }
    assert!(read >= 12, "the packs' files were read ({read})");
    assert!(
        found.is_empty(),
        "jargon in the catalogue's packs (docs/REDACTION_INTERFACE.md):\n{}",
        found.join("\n")
    );
}

/// The catalogue of connectors (ADR-248): the administration shows each
/// application's texts, its steps at the publisher and its note.
const CONNECTORS: &str = "connectors/src/catalog/connectors.json";

#[test]
fn no_jargon_in_the_catalogue_of_connectors() {
    let forbidden = Regex::new(FORBIDDEN).unwrap();
    let text = fs::read_to_string(root().join(CONNECTORS)).unwrap();
    let applications: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
    let mut found = Vec::new();
    let mut read = 0;
    for application in &applications {
        let steps = &application["authorization"]["steps"];
        let shown = ["name", "publisher", "summary", "note"]
            .map(|field| &application[field])
            .into_iter()
            .chain([steps]);
        for words in shown.filter_map(serde_json::Value::as_str) {
            read += 1;
            if let Some(word) = forbidden.find(words) {
                found.push(format!(
                    "{}: « {words} » ({})",
                    application["key"],
                    word.as_str()
                ));
            }
        }
    }
    assert!(read >= 60, "the applications' texts were read ({read})");
    assert!(
        found.is_empty(),
        "jargon in the catalogue of connectors (docs/REDACTION_INTERFACE.md):\n{}",
        found.join("\n")
    );
}
