//! The manual never falls behind the interface (ADR-228): every screen of
//! the menu and every tab of the administration has its page, titled with
//! the label the interface shows and listed in the manual's contents; every
//! page is listed there; every link between its pages leads to one, and to
//! the heading it names. Every page is built into the server for the
//! assistant to read (ADR-241).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use mimorya_core::manual::{manual, page_keys};
use regex::Regex;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|_| panic!("{} unreadable", path.display()))
}

/// The `label` of each entry of a TypeScript list, in order, between single
/// or double quotes; every entry's `label:` is read, or the test fails.
fn labels(file: &str) -> Vec<String> {
    let text = read(&root().join(file));
    let label = Regex::new(r#"\blabel: (?:'([^']+)'|"([^"]+)")"#).unwrap();
    let read: Vec<String> = label
        .captures_iter(&text)
        .map(|found| found.get(1).or(found.get(2)).unwrap().as_str().to_string())
        .collect();
    // Every `label:` but the type's own declaration (`label: string`).
    let count = |pattern: &str| Regex::new(pattern).unwrap().find_iter(&text).count();
    let entries = count(r"\blabel:") - count(r"\blabel: string\b");
    assert_eq!(read.len(), entries, "{file}: a label was not read");
    read
}

/// The pages of one part of the manual, by file name.
fn pages(part: &str) -> BTreeSet<String> {
    fs::read_dir(root().join("docs/manuel").join(part))
        .unwrap_or_else(|_| panic!("docs/manuel/{part} unreadable"))
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md"))
        .collect()
}

/// The page of the contents' link whose text is `label`, in `part`.
fn listed_page(contents: &str, part: &str, label: &str) -> Option<String> {
    let link = Regex::new(&format!(
        r"\[{}\]\({part}/([a-z0-9-]+\.md)\)",
        regex::escape(label)
    ))
    .unwrap();
    link.captures(contents).map(|found| found[1].to_string())
}

/// The anchors GitHub gives the headings of a page: each in lower case, its
/// letters, digits, hyphens and underscores kept, each space a hyphen, the
/// rest dropped; a heading met again takes `-1`, `-2`…
fn anchors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
        }
        // A heading is one to six `#` and a space, outside a fenced block.
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let Some(heading) = line
            .get(hashes..)
            .filter(|rest| !fenced && (1..=6).contains(&hashes) && rest.starts_with(' '))
        else {
            continue;
        };
        let slug: String = heading
            .trim()
            .chars()
            .flat_map(|c| match c {
                ' ' => vec!['-'],
                c if c.is_alphanumeric() || c == '-' || c == '_' => c.to_lowercase().collect(),
                _ => vec![],
            })
            .collect();
        let mut anchor = slug.clone();
        let mut again = 0;
        while !found.insert(anchor.clone()) {
            again += 1;
            anchor = format!("{slug}-{again}");
        }
    }
    found
}

fn title(part: &str, page: &str) -> String {
    let text = read(&root().join("docs/manuel").join(part).join(page));
    text.lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .unwrap_or_else(|| panic!("{part}/{page} has no title"))
        .to_string()
}

#[test]
fn every_screen_of_the_menu_and_tab_of_the_administration_has_its_page() {
    let contents = read(&root().join("docs/manuel/README.md"));
    let menu = labels("apps/web/components/shell/nav.ts");
    let tabs = labels("apps/web/lib/admin-sections.ts");
    assert!(menu.len() >= 7 && tabs.len() >= 14, "the labels were read");
    let screens = menu.iter().filter(|label| *label != "Administration");
    for (part, label) in screens
        .map(|label| ("utilisateur", label))
        .chain(tabs.iter().map(|label| ("administration", label)))
    {
        let page = listed_page(&contents, part, label)
            .unwrap_or_else(|| panic!("« {label} » has no page listed in the contents"));
        assert_eq!(title(part, &page), *label, "{part}/{page}");
    }
}

#[test]
fn every_page_is_listed_and_every_link_leads_to_a_page() {
    let manual = root().join("docs/manuel");
    let contents = read(&manual.join("README.md"));
    for part in ["utilisateur", "administration"] {
        for page in pages(part) {
            assert!(
                contents.contains(&format!("]({part}/{page})")),
                "{part}/{page} is not listed in the contents"
            );
        }
    }
    // Relative links to a Markdown file, to a heading of it, or to a
    // heading of the page itself.
    let link = Regex::new(r"\]\(([^)#:\s]*?\.md)?(?:#([^)\s]+))?\)").unwrap();
    let mut files = vec![manual.join("README.md"), manual.join("glossaire.md")];
    for part in ["utilisateur", "administration"] {
        files.extend(
            pages(part)
                .into_iter()
                .map(|page| manual.join(part).join(page)),
        );
    }
    let mut followed = 0;
    for file in &files {
        let text = read(file);
        let folder = file.parent().unwrap();
        for found in link.captures_iter(&text) {
            let target = match found.get(1) {
                Some(path) => folder.join(path.as_str()),
                None if found.get(2).is_some() => file.clone(),
                None => continue,
            };
            followed += 1;
            assert!(
                target.is_file(),
                "{}: {} leads to no file",
                file.display(),
                &found[0]
            );
            if let Some(heading) = found.get(2) {
                assert!(
                    anchors(&read(&target)).contains(heading.as_str()),
                    "{}: {} leads to no heading",
                    file.display(),
                    &found[0]
                );
            }
        }
    }
    assert!(followed > 50, "the links were read");
}

/// The pages under `dir`, at any depth, by key: their path from
/// `docs/manuel`, without `.md`; its contents (`README.md`) left aside.
fn page_keys_under(dir: &Path, prefix: &str, keys: &mut BTreeSet<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|_| panic!("{} unreadable", dir.display()));
    for entry in entries.map(|entry| entry.unwrap()) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let key = format!("{prefix}{}", name.trim_end_matches(".md"));
        if entry.file_type().unwrap().is_dir() {
            page_keys_under(&entry.path(), &format!("{key}/"), keys);
        } else if name.ends_with(".md") && key != "README" {
            keys.insert(key);
        }
    }
}

#[test]
fn every_page_is_given_to_the_assistant() {
    let mut folder = BTreeSet::new();
    page_keys_under(&root().join("docs/manuel"), "", &mut folder);
    assert!(folder.len() > 30, "the pages were read");
    let built: BTreeSet<String> = page_keys().map(String::from).collect();
    assert_eq!(
        built, folder,
        "a page of the folder is not built into the server"
    );
    let read: BTreeSet<String> = (manual().pages().iter())
        .map(|page| page.key.to_string())
        .collect();
    assert_eq!(
        read, folder,
        "a page has no title or no subject in the contents"
    );
}
