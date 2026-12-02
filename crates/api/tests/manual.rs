//! The manual never falls behind the interface (ADR-228): every screen of
//! the menu and every tab of the administration has its page, titled with
//! the label the interface shows and listed in the manual's contents; every
//! page is listed there; every link between its pages leads to one.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|_| panic!("{} unreadable", path.display()))
}

/// The `label: '…'` of each entry of a TypeScript list, in order.
fn labels(file: &str) -> Vec<String> {
    let label = Regex::new(r"label: '([^']+)'").unwrap();
    label
        .captures_iter(&read(&root().join(file)))
        .map(|found| found[1].to_string())
        .collect()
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
    assert!(menu.len() >= 9 && tabs.len() >= 14, "the labels were read");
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
    // Relative links to Markdown files, an anchor after them allowed.
    let link = Regex::new(r"\]\(([^)#:\s]+\.md)(?:#[^)]*)?\)").unwrap();
    let mut files = vec![manual.join("README.md"), manual.join("glossaire.md")];
    for part in ["utilisateur", "administration"] {
        files.extend(
            pages(part)
                .into_iter()
                .map(|page| manual.join(part).join(page)),
        );
    }
    let mut followed = 0;
    for file in files {
        let text = read(&file);
        let folder = file.parent().unwrap();
        for found in link.captures_iter(&text) {
            followed += 1;
            assert!(
                folder.join(&found[1]).is_file(),
                "{}: {} leads to no file",
                file.display(),
                &found[1]
            );
        }
    }
    assert!(followed > 50, "the links were read");
}
