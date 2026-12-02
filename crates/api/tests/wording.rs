//! The words a person reads from the platform outside the advanced
//! administration (ADR-229, docs/REDACTION_INTERFACE.md), as the API and the
//! assistant write them: refusals, stop reasons, validations, e-mails and
//! the messages of Slack, Telegram and Teams. Every string of the crates
//! that reads as French (an accented letter, a typographic apostrophe or
//! quote) is checked, but those of the files listed apart, each with its
//! reason, and the tests'. The interface's own texts are checked by
//! `apps/web/scripts/check-wording.mjs`.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

/// The crates whose words reach people.
const CRATES: [&str; 4] = ["api", "agent", "core", "connectors"];

/// Files and folders not read by the people this checks for, and why.
const APART: [(&str, &str); 14] = [
    (
        "api/src/services/admin/",
        "the administration, read again at step 2 (ADR-229)",
    ),
    (
        "api/src/routes/admin/",
        "the administration, read again at step 2",
    ),
    ("api/src/bin/", "the operator's commands"),
    (
        "api/src/services/installation/",
        "the operator's installation check",
    ),
    ("api/src/services/provisioning/", "the operator's commands"),
    (
        "api/src/services/supply_alerts/",
        "e-mails to the company's administrators",
    ),
    (
        "api/src/services/skill_proposal_notice/",
        "e-mails to the skills' administrators",
    ),
    (
        "api/src/services/policy_proposal_notice/",
        "e-mails to the policies' administrators",
    ),
    (
        "core/src/processing_register/",
        "the register, read by the data protection officer",
    ),
    (
        "core/src/policy_rules/",
        "access policies, advanced administration",
    ),
    (
        "agent/src/llm/escalation.rs",
        "the model's settings, read again at step 2",
    ),
    (
        "agent/src/decision/usage.rs",
        "the decision service's settings, read again at step 2",
    ),
    (
        "agent/src/runtime/delegation/prompt.rs",
        "instructions to the model, not to a person",
    ),
    (
        "api/src/services/connectors/tenant_tools.rs",
        "a skill evaluation's note, for administrators",
    ),
];

/// Words that stay where they are, and why: the file, a part of the very
/// string that holds them. One that matches nothing fails, so that none
/// outlives its reason.
const EXCEPTIONS: [(&str, &str, &str); 2] = [
    (
        "agent/src/decision/injection.rs",
        "adressées à un assistant d’IA ou à un agent",
        "a question to the decision service about what an external content says, not to a person",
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
/// closes it. What follows such an item is read as the rest of the file.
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
        let mut depth = 0usize;
        let mut end = item.len();
        for (index, c) in item[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + index + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = &item[end..];
    }
    kept.push_str(rest);
    kept
}

#[test]
fn tests_are_left_and_what_follows_them_read() {
    let text = "a\n#[cfg(test)]\nmod tests;\nb\n#[cfg(test)]\nfn f() { if x { y } }\nc\n#[cfg(test)]\nmod t {\n}\n";
    assert_eq!(without_tests(text), "a\n\nb\n\nc\n\n");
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
