//! A page of the manual as the assistant reads it (ADR-241): its title (the
//! label of its screen), its introduction and its sections, each under its
//! heading. A link is left as its text, which names the page or the screen
//! it leads to; the « Références » section (ADRs and code, for whoever
//! maintains the platform) is left out. A line of a code block, fenced by
//! backticks or tildes, is never taken for a heading.

use std::sync::LazyLock;

use regex::Regex;

/// The section left out: what it cites is for whoever maintains the platform.
const LEFT_OUT: &str = "Références";

/// A Markdown link: its text, which may run over two lines, then its
/// target, which holds no space.
static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\[\]]+)\]\([^()\s]+\)").expect("the link pattern is valid"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualSection {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualPage {
    /// Its path under `docs/manuel`, without `.md` (`utilisateur/memoire`).
    pub key: &'static str,
    pub title: String,
    /// Its subject in one line, from the manual's contents.
    pub subject: String,
    pub introduction: String,
    pub sections: Vec<ManualSection>,
}

impl ManualPage {
    /// The page written `text`, or `None` without a title.
    pub(super) fn read(key: &'static str, text: &str, subject: String) -> Option<Self> {
        let mut title = None;
        let mut introduction = String::new();
        let mut sections: Vec<ManualSection> = Vec::new();
        // The fence a code block opened with, until the same closes it.
        let mut fenced: Option<&str> = None;
        for line in text.lines() {
            if let Some(fence) = fence(line) {
                match fenced {
                    None => fenced = Some(fence),
                    Some(open) if open == fence => fenced = None,
                    Some(_) => {}
                }
            } else if fenced.is_none() {
                if let Some(heading) = line.strip_prefix("# ").filter(|_| title.is_none()) {
                    title = Some(heading.trim().to_string());
                    continue;
                }
                if let Some(heading) = line.strip_prefix("## ") {
                    sections.push(ManualSection {
                        title: heading.trim().to_string(),
                        text: String::new(),
                    });
                    continue;
                }
            }
            let body = match sections.last_mut() {
                Some(section) => &mut section.text,
                None if title.is_some() => &mut introduction,
                None => continue,
            };
            body.push_str(line);
            body.push('\n');
        }
        let sections = sections
            .into_iter()
            .filter(|section| section.title != LEFT_OUT)
            .map(|section| ManualSection {
                text: shown(&section.text),
                title: section.title,
            })
            .collect();
        Some(Self {
            key,
            title: title?,
            subject: shown(&subject),
            introduction: shown(&introduction),
            sections,
        })
    }

    /// The whole page: its introduction, then each section under its heading.
    pub fn text(&self) -> String {
        let mut text = self.introduction.clone();
        for section in &self.sections {
            text.push_str(&format!("\n\n## {}\n\n{}", section.title, section.text));
        }
        text
    }

    /// The section titled `title`, whatever its case or its apostrophes.
    pub fn section(&self, title: &str) -> Option<&ManualSection> {
        let asked = comparable(title);
        self.sections
            .iter()
            .find(|section| comparable(&section.title) == asked)
    }

    /// The titles of its sections, in order.
    pub fn section_titles(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.title.as_str()).collect()
    }
}

/// The fence a line opens or closes a code block with, if it does.
fn fence(line: &str) -> Option<&'static str> {
    let line = line.trim_start();
    ["```", "~~~"]
        .into_iter()
        .find(|fence| line.starts_with(fence))
}

/// A text as the assistant reads it: each link left as its text, trimmed.
fn shown(text: &str) -> String {
    LINK.replace_all(text.trim(), "$1").into_owned()
}

/// A title compared: in lower case, every apostrophe the straight one.
fn comparable(title: &str) -> String {
    title.trim().to_lowercase().replace(['’', '‘'], "'")
}
