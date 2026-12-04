use crate::skill_eval_cases::MAX_CASES_PER_SKILL;
use crate::skill_rules::MAX_CONTENT_CHARS;

use super::builtin::BUILTIN;
use super::*;

const MANIFEST_OK: &str = r#"{
  "title": "Essai",
  "description": "Un paquet d’essai.",
  "skills": [
    {
      "name": "essai",
      "description": "Une compétence d’essai.",
      "version": 1,
      "suggestion": "Fais l’essai.",
      "qualityCriteria": ["Répond à la demande."],
      "cases": [{ "name": "Cas", "request": "Fais l’essai.", "criteria": ["Répond."] }]
    }
  ]
}"#;

fn read(manifest: &str, files: &[(&str, &str)]) -> Result<CatalogPack, String> {
    let mut all = vec![(MANIFEST, manifest)];
    all.extend_from_slice(files);
    read_pack("essai", &all)
}

#[test]
fn every_built_in_pack_reads_and_passes_its_checks() {
    for (key, files) in BUILTIN {
        let pack = read_pack(key, files).unwrap_or_else(|problem| panic!("{problem}"));
        for skill in &pack.skills {
            assert!(
                skill.cases.len() >= 3,
                "{}: three cases at least",
                skill.name
            );
            assert!(!skill.quality_criteria.is_empty(), "{}", skill.name);
            // A prudent time per use, which the ADR justifies (ADR-245).
            let minutes = skill
                .minutes_saved
                .unwrap_or_else(|| panic!("{}", skill.name));
            assert!((5..=20).contains(&minutes), "{}: {minutes}", skill.name);
        }
    }
    assert_eq!(builtin_packs().len(), BUILTIN.len());
    let keys: Vec<&str> = builtin_packs().iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        ["tous-metiers", "btp-maintenance", "conseil-services"]
    );
}

#[test]
fn a_skill_name_is_one_skill_across_the_catalogue() {
    let mut names: Vec<&str> = builtin_packs()
        .iter()
        .flat_map(|p| p.skills.iter().map(|s| s.name.as_str()))
        .collect();
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(
        names.len(),
        all,
        "a skill's name is its own across the packs"
    );
}

#[test]
fn a_skill_is_found_in_its_own_pack_only() {
    let catalog = SkillCatalog::builtin();
    let (pack, skill) = catalog
        .find("btp-maintenance", "rapport-intervention")
        .unwrap();
    assert_eq!(pack.title, "BTP et maintenance");
    assert_eq!(skill.version, 1);
    assert!(
        catalog
            .find("tous-metiers", "rapport-intervention")
            .is_none()
    );
    assert!(catalog.find("inconnu", "rapport-intervention").is_none());
}

#[test]
fn a_pack_reads_its_manifest_and_contents() {
    let pack = read(MANIFEST_OK, &[("essai.md", "# Essai\r\n\n1. Faire.\n\n")]).unwrap();
    assert_eq!(pack.key, "essai");
    let skill = &pack.skills[0];
    assert_eq!(skill.content, "# Essai\n\n1. Faire.");
    assert!(!skill.model_escalation);
    assert_eq!(skill.cases[0].criteria, ["Répond."]);
}

#[test]
fn a_pack_is_refused_for_what_an_administrator_would_be() {
    let content = [("essai.md", "# Essai")];
    let refused =
        |manifest: String, files: &[(&str, &str)]| read(&manifest, files).expect_err(&manifest);
    // A file that belongs to no skill, or a skill without its content.
    assert!(refused(MANIFEST_OK.into(), &[]).contains("contenu manque"));
    let stray = refused(MANIFEST_OK.into(), &[content[0], ("lisez-moi.md", "x")]);
    assert!(stray.contains("lisez-moi.md"), "{stray}");
    // A field the format does not know.
    let unknown = MANIFEST_OK.replace("\"version\": 1,", "\"version\": 1, \"prix\": 3,");
    assert!(refused(unknown, &content).contains("illisible"));
    for (from, to) in [
        ("\"name\": \"essai\"", "\"name\": \"Essai\""),
        ("\"version\": 1", "\"version\": 0"),
        (
            "Fais l’essai.\",\n      \"quality",
            "Fais\\nl’essai.\",\n      \"quality",
        ),
        ("[\"Répond à la demande.\"]", "[]"),
        ("\"criteria\": [\"Répond.\"]", "\"criteria\": []"),
        ("\"title\": \"Essai\"", "\"title\": \"\""),
    ] {
        let manifest = MANIFEST_OK.replace(from, to);
        assert_ne!(manifest, MANIFEST_OK, "{from}");
        refused(manifest, &content);
    }
    // Hidden characters, in the content as in a description.
    refused(MANIFEST_OK.into(), &[("essai.md", "# Essai\u{200B}")]);
    refused(
        MANIFEST_OK.replace("Une compétence", "Une\u{202E} compétence"),
        &content,
    );
    // The same skill twice, the same case twice.
    let twice = MANIFEST_OK.replace(
        "\"skills\": [\n    {",
        "\"skills\": [\n    { \"name\": \"essai\", \"description\": \"Un autre essai.\", \"version\": 1, \
         \"suggestion\": \"s\", \"qualityCriteria\": [\"q\"], \"cases\": [{ \"name\": \"Cas\", \
         \"request\": \"r\", \"criteria\": [\"c\"] }] },\n    {",
    );
    let twice = refused(twice, &content);
    assert!(twice.contains("deux fois"), "{twice}");
    let cases = MANIFEST_OK.replace(
        "\"cases\": [{",
        "\"cases\": [{ \"name\": \"Cas\", \"request\": \"r\", \"criteria\": [\"c\"] }, {",
    );
    let cases = refused(cases, &content);
    assert!(cases.contains("deux fois"), "{cases}");
    // A pack's own name.
    let all = [(MANIFEST, MANIFEST_OK), content[0]];
    assert!(read_pack("Essai", &all).is_err());
    assert!(
        read_pack("essai", &[content[0]])
            .unwrap_err()
            .contains(MANIFEST)
    );
}

/// A pack of `skills` skills of `cases` cases each, and their contents.
fn sized(skills: usize, cases: usize) -> (String, Vec<(String, String)>) {
    let case = |n: usize| {
        format!(r#"{{ "name": "Cas {n}", "request": "Fais l’essai.", "criteria": ["Répond."] }}"#)
    };
    let skill = |n: usize| {
        let cases: Vec<String> = (0..cases).map(case).collect();
        format!(
            r#"{{ "name": "essai-{n}", "description": "Une compétence d’essai.", "version": 1,
              "suggestion": "Fais l’essai.", "qualityCriteria": ["Répond."],
              "cases": [{}] }}"#,
            cases.join(", ")
        )
    };
    let all: Vec<String> = (0..skills).map(skill).collect();
    let manifest = format!(
        r#"{{ "title": "Essai", "description": "Un paquet d’essai.", "skills": [{}] }}"#,
        all.join(", ")
    );
    let files = (0..skills)
        .map(|n| (format!("essai-{n}.md"), "# Essai".to_owned()))
        .collect();
    (manifest, files)
}

fn read_sized(skills: usize, cases: usize) -> Result<CatalogPack, String> {
    let (manifest, files) = sized(skills, cases);
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    read(&manifest, &files)
}

#[test]
fn a_pack_holds_its_cases_and_skills_within_their_bounds() {
    let most_cases = usize::try_from(MAX_CASES_PER_SKILL).unwrap();
    assert!(read_sized(MAX_SKILLS_PER_PACK, most_cases).is_ok());
    for (skills, cases) in [(1, 0), (1, most_cases + 1), (MAX_SKILLS_PER_PACK + 1, 1)] {
        let refused = read_sized(skills, cases).expect_err("refused");
        let said = if skills > MAX_SKILLS_PER_PACK {
            "compétences par paquet"
        } else {
            "cas d’évaluation"
        };
        assert!(refused.contains(said), "{refused}");
    }
}

#[test]
fn a_pack_s_skill_keeps_the_administration_s_bounds() {
    let content = [("essai.md", "# Essai")];
    let short = MANIFEST_OK.replace("Une compétence d’essai.", "Courte.");
    let short = read(&short, &content).unwrap_err();
    assert!(short.contains("Description : de 10 à 300"), "{short}");
    let most = usize::try_from(MAX_CONTENT_CHARS).unwrap();
    assert!(read(MANIFEST_OK, &[("essai.md", &"é".repeat(most))]).is_ok());
    let long = read(MANIFEST_OK, &[("essai.md", &"é".repeat(most + 1))]).unwrap_err();
    assert!(long.contains("20000 caractères au plus"), "{long}");
}

#[test]
fn an_operator_s_packs_follow_the_platform_s_and_keep_the_catalogue_whole() {
    let pack = |key: &str, skill: &str| {
        let manifest =
            MANIFEST_OK.replace("\"name\": \"essai\"", &format!("\"name\": \"{skill}\""));
        let file = format!("{skill}.md");
        read_pack(key, &[(MANIFEST, &manifest), (&file, "# Essai")]).unwrap()
    };
    let catalog =
        SkillCatalog::with_operator_packs(vec![pack("maison", "procedure-maison")]).unwrap();
    let keys: Vec<&str> = catalog.packs().iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "tous-metiers",
            "btp-maintenance",
            "conseil-services",
            "maison"
        ]
    );
    assert!(catalog.find("maison", "procedure-maison").is_some());
    // A key, or a skill's name, already the catalogue's.
    let taken = SkillCatalog::with_operator_packs(vec![pack("tous-metiers", "autre")]);
    assert!(taken.unwrap_err().contains("porte déjà ce nom"));
    let named = SkillCatalog::with_operator_packs(vec![pack("maison", "rapport-intervention")]);
    let named = named.unwrap_err();
    assert!(named.contains("btp-maintenance"), "{named}");
    let twice = vec![pack("maison", "procedure-maison"), pack("maison", "autre")];
    assert!(SkillCatalog::with_operator_packs(twice).is_err());
    // As many packs as the operator may add, and no more.
    let many = |n: usize| {
        (0..n)
            .map(|i| pack(&format!("paquet-{i}"), &format!("essai-{i}")))
            .collect()
    };
    assert!(SkillCatalog::with_operator_packs(many(MAX_OPERATOR_PACKS)).is_ok());
    assert!(SkillCatalog::with_operator_packs(many(MAX_OPERATOR_PACKS + 1)).is_err());
}

#[test]
fn the_welcome_suggests_the_held_skills_in_the_catalogue_s_order() {
    let catalog = SkillCatalog::builtin();
    let names = |held: &[(&str, &str)]| -> Vec<String> {
        let suggested = catalog.suggested(held);
        suggested.iter().map(|s| s.name.clone()).collect()
    };
    // The catalogue's order, whatever the order held.
    let held = [
        ("btp-maintenance", "rapport-intervention"),
        ("tous-metiers", "synthese-document"),
    ];
    assert_eq!(names(&held), ["synthese-document", "rapport-intervention"]);
    // A skill named by another pack than its own, or by a pack the
    // catalogue no longer offers, suggests nothing.
    let stray = [
        ("tous-metiers", "rapport-intervention"),
        ("retire", "synthese-document"),
        ("btp-maintenance", "inconnue"),
    ];
    assert!(names(&stray).is_empty());
    // As many as the welcome shows, and no more.
    let many = [
        ("conseil-services", "relance-paiement"),
        ("btp-maintenance", "preparation-chantier"),
        ("tous-metiers", "reponse-email-client"),
        ("tous-metiers", "compte-rendu-reunion"),
    ];
    assert_eq!(WELCOME_SUGGESTIONS, 2);
    assert_eq!(
        names(&many),
        ["compte-rendu-reunion", "reponse-email-client"]
    );
    let (_, skill) = catalog.find("tous-metiers", "synthese-document").unwrap();
    assert_eq!(catalog.suggested(&held)[0].suggestion, skill.suggestion);
}

#[test]
fn a_pack_may_say_the_time_a_skill_saves_within_its_bounds() {
    let content = [("essai.md", "# Essai\n\n1. Faire.")];
    let without = read(MANIFEST_OK, &content).unwrap();
    assert_eq!(without.skills[0].minutes_saved, None);
    let with = MANIFEST_OK.replace(r#""version": 1,"#, r#""version": 1, "minutesSaved": 15,"#);
    assert_eq!(
        read(&with, &content).unwrap().skills[0].minutes_saved,
        Some(15)
    );
    for refused in [0, 481] {
        let manifest = MANIFEST_OK.replace(
            r#""version": 1,"#,
            &format!(r#""version": 1, "minutesSaved": {refused},"#),
        );
        let problem = read(&manifest, &content).unwrap_err();
        assert!(problem.contains("de 1 à 480 minutes"), "{problem}");
    }
}
