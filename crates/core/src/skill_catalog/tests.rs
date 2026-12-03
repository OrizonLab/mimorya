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
    let (pack, skill) = find_skill("btp-maintenance", "rapport-intervention").unwrap();
    assert_eq!(pack.title, "BTP et maintenance");
    assert_eq!(skill.version, 1);
    assert!(find_skill("tous-metiers", "rapport-intervention").is_none());
    assert!(find_skill("inconnu", "rapport-intervention").is_none());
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
        ("\"cases\": [{", "\"cases\": [], \"x\": [{"),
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
        "\"skills\": [\n    { \"name\": \"essai\", \"description\": \"d\", \"version\": 1, \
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

/// What the charter keeps from a person's eyes (docs/REDACTION_INTERFACE.md,
/// checked in Rust strings by `crates/api/tests/wording.rs`): the packs'
/// texts, read in the administration, are held to it too.
const JARGON: [&str; 15] = [
    "run",
    "runs",
    "webhook",
    "webhooks",
    "token",
    "tokens",
    "prompt",
    "prompts",
    "payload",
    "payloads",
    "endpoint",
    "endpoints",
    "agent",
    "agents",
    "llm",
];

#[test]
fn a_pack_s_texts_follow_the_interface_charter() {
    for pack in builtin_packs() {
        let mut texts = vec![pack.title.as_str(), pack.description.as_str()];
        for skill in &pack.skills {
            texts.extend([
                skill.description.as_str(),
                skill.suggestion.as_str(),
                skill.content.as_str(),
            ]);
            texts.extend(skill.quality_criteria.iter().map(String::as_str));
            for case in &skill.cases {
                texts.extend([case.name.as_str(), case.request.as_str()]);
                texts.extend(case.criteria.iter().map(String::as_str));
            }
        }
        for text in texts {
            let jargon = text
                .split(|c: char| !c.is_alphanumeric())
                .find(|word| JARGON.contains(&word.to_lowercase().as_str()));
            assert!(jargon.is_none(), "{}: « {text} » says {jargon:?}", pack.key);
        }
    }
}
