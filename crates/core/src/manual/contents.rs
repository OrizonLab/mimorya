//! A page's subject, as the manual's contents give it in one line: a row of
//! its tables (`| [Titre](page.md) | Sujet |`) or an item of its lists
//! (`- [Titre](page.md) : sujet.`).

/// The subject the contents give the page `key`, if they list it.
pub(super) fn subject(contents: &str, key: &str) -> Option<String> {
    let link = format!("]({key}.md)");
    contents.lines().find_map(|line| {
        let after = &line[line.find(&link)? + link.len()..];
        let written = match after.trim_start().strip_prefix('|') {
            Some(cell) => cell.split('|').next()?,
            None => after.trim_start().strip_prefix(':')?,
        };
        let subject = written.trim().trim_end_matches('.');
        (!subject.is_empty()).then(|| capitalised(subject))
    })
}

/// `text` with its first letter in capital.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
