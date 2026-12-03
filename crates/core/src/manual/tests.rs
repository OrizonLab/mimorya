use super::contents::subject;
use super::files::{CONTENTS, PAGES};
use super::{ManualPage, manual, page_keys};

#[test]
fn every_page_is_read_with_its_subject_from_the_contents() {
    let pages = manual().pages();
    assert_eq!(
        pages.len(),
        PAGES.len(),
        "a page has no title or no subject"
    );
    let keys: Vec<&str> = pages.iter().map(|page| page.key).collect();
    assert_eq!(keys, page_keys().collect::<Vec<_>>());
    for page in pages {
        assert!(!page.title.is_empty(), "{}", page.key);
        assert!(!page.subject.is_empty(), "{}", page.key);
        assert!(!page.sections.is_empty(), "{}", page.key);
    }
    let memory = manual().page("utilisateur/memoire").unwrap();
    assert_eq!(memory.title, "Mémoire");
    assert_eq!(
        memory.subject,
        "Ce que l'assistant retient de vous, de votre équipe et de l'entreprise, et les leçons"
    );
    // A list's item, not a table's row: the glossary.
    assert_eq!(
        manual().page("glossaire").unwrap().subject,
        "Les mots du manuel"
    );
    assert!(manual().page("README").is_none());
    assert!(manual().page("utilisateur/inconnue").is_none());
}

#[test]
fn a_link_of_the_contents_outside_its_lists_gives_no_subject() {
    // « Rôles » is linked in « Comment lire ce manuel » before its row.
    assert_eq!(
        subject(CONTENTS, "administration/roles").as_deref(),
        Some("Rôles et permissions, dont celles qui ne se délèguent pas")
    );
    assert_eq!(
        subject(
            "Voir [rôles](administration/roles.md).",
            "administration/roles"
        ),
        None
    );
    assert_eq!(subject(CONTENTS, "utilisateur/inconnue"), None);
}

#[test]
fn links_are_left_as_their_text_and_the_references_out() {
    for page in manual().pages() {
        let text = page.text();
        assert!(!text.contains("]("), "{}: a link is left", page.key);
        assert!(page.section("Références").is_none(), "{}", page.key);
        assert!(
            !text.contains("crates/"),
            "{}: a code reference is left",
            page.key
        );
    }
    let roles = manual().page("administration/roles").unwrap();
    let seen = &roles.section("Voir aussi").unwrap().text;
    assert!(seen.contains("Utilisateurs"), "{seen}");
}

#[test]
fn the_product_is_never_named() {
    // An installation carries its own brand (ADR-222): only what the server
    // names whatever the brand keeps the platform's name (its commands, its
    // variables, the DNS record that proves a domain).
    let fixed = [
        "mimorya-admin",
        "mimorya-verification=",
        "_mimorya.",
        "MIMORYA_",
    ];
    for page in manual().pages() {
        let mut said = format!("{}\n{}\n{}", page.title, page.subject, page.text());
        for name in fixed {
            said = said.replace(name, "");
        }
        assert!(!said.to_lowercase().contains("mimorya"), "{}", page.key);
    }
}

#[test]
fn every_section_of_a_page_has_its_own_title_and_every_subject_no_link() {
    for page in manual().pages() {
        let titles = page.section_titles();
        let mut distinct = titles.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(
            distinct.len(),
            titles.len(),
            "{}: a section title twice",
            page.key
        );
        assert!(!page.subject.contains("]("), "{}", page.key);
    }
}

#[test]
fn a_page_is_read_by_its_title_introduction_and_sections() {
    // A link over two lines, a fence of tildes holding one of backticks.
    let text = "Avant le titre.\n# Écran\n\nÀ quoi il sert, [voir la\npage](autre.md#ancre).\n\n\
                ## Qui y a accès\n\nTous.\n\n### Détail\n\nGardé.\n\n```bash\n## pas un titre\n```\n\n\
                ~~~\n```\n## toujours pas\n~~~\n\n\
                ## Références\n\n- ADR-001\n\n## Voir aussi\n\n- [Autre](autre.md)\n";
    let page = ManualPage::read("utilisateur/ecran", text, "Sujet, [lié](x.md)".into()).unwrap();
    assert_eq!(page.title, "Écran");
    assert_eq!(page.subject, "Sujet, lié");
    assert_eq!(page.introduction, "À quoi il sert, voir la\npage.");
    assert_eq!(page.section_titles(), ["Qui y a accès", "Voir aussi"]);
    let access = &page.section("qui y a accès").unwrap().text;
    assert_eq!(
        access,
        "Tous.\n\n### Détail\n\nGardé.\n\n```bash\n## pas un titre\n```\n\n\
         ~~~\n```\n## toujours pas\n~~~"
    );
    assert_eq!(page.section("Voir aussi").unwrap().text, "- Autre");
    assert!(
        page.text()
            .starts_with("À quoi il sert, voir la\npage.\n\n## Qui y a accès\n\nTous.")
    );
    assert!(!page.text().contains("ADR-001"));
    assert!(ManualPage::read("x", "Sans titre.\n## Section\n", String::new()).is_none());
}

#[test]
fn a_section_is_found_whatever_its_case_or_its_apostrophes() {
    let page = manual().page("administration/circuit-validation").unwrap();
    let wanted = "Choisir le niveau d'autonomie";
    for asked in [
        wanted,
        "choisir le niveau d’autonomie",
        " CHOISIR LE NIVEAU D'AUTONOMIE ",
    ] {
        assert_eq!(
            page.section(asked).map(|s| s.title.as_str()),
            Some(wanted),
            "{asked}"
        );
    }
    assert!(page.section("Choisir le niveau").is_none());
}
