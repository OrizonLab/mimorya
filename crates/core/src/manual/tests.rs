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
    // An installation carries its own brand (ADR-222): the commands and the
    // variables of the server keep the platform's name, in their own case.
    for page in manual().pages() {
        assert!(!page.title.contains("Mimorya"), "{}", page.key);
        assert!(!page.text().contains("Mimorya"), "{}", page.key);
    }
}

#[test]
fn a_page_is_read_by_its_title_introduction_and_sections() {
    let text = "Avant le titre.\n# Écran\n\nÀ quoi il sert, [voir](autre.md#ancre).\n\n\
                ## Qui y a accès\n\nTous.\n\n### Détail\n\nGardé.\n\n```bash\n## pas un titre\n```\n\n\
                ## Références\n\n- ADR-001\n\n## Voir aussi\n\n- [Autre](autre.md)\n";
    let page = ManualPage::read("utilisateur/ecran", text, "Sujet".into()).unwrap();
    assert_eq!(page.title, "Écran");
    assert_eq!(page.introduction, "À quoi il sert, voir.");
    assert_eq!(page.section_titles(), ["Qui y a accès", "Voir aussi"]);
    let access = &page.section("qui y a accès").unwrap().text;
    assert_eq!(
        access,
        "Tous.\n\n### Détail\n\nGardé.\n\n```bash\n## pas un titre\n```"
    );
    assert_eq!(page.section("Voir aussi").unwrap().text, "- Autre");
    assert!(
        page.text()
            .starts_with("À quoi il sert, voir.\n\n## Qui y a accès\n\nTous.")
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
