use std::path::PathBuf;

use super::*;

const MANIFEST_TEXT: &str = r#"{
  "title": "Maison",
  "description": "Les procédures de la maison.",
  "skills": [
    {
      "name": "procedure-maison",
      "description": "Une procédure de la maison.",
      "version": 2,
      "suggestion": "Suis la procédure de la maison.",
      "qualityCriteria": ["Suit la procédure."],
      "cases": [{ "name": "Cas", "request": "Suis la procédure.", "criteria": ["La suit."] }]
    }
  ]
}"#;

/// A pack's files: each one's name and bytes.
type Files<'a> = &'a [(&'a str, &'a [u8])];

/// A packs folder of this test alone, emptied first: each pack's files.
fn folder(test: &str, packs: &[(&str, Files)]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mimorya-packs-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    for (pack, files) in packs {
        fs::create_dir(path.join(pack)).unwrap();
        for (name, bytes) in *files {
            fs::write(path.join(pack).join(name), bytes).unwrap();
        }
    }
    path
}

fn maison() -> Vec<(&'static str, &'static [u8])> {
    vec![
        (MANIFEST, MANIFEST_TEXT.as_bytes()),
        ("procedure-maison.md", b"# Procedure\n\n1. Suivre."),
        (".DS_Store", b"\0"),
    ]
}

/// Why the folder `path` is refused, the folder removed once read.
fn refused(path: PathBuf) -> String {
    let said = format!("{:#}", read_folder(&path).unwrap_err());
    let _ = fs::remove_dir_all(&path);
    said
}

#[test]
fn the_packs_are_read_in_order_hidden_files_left_alone() {
    let maison = maison();
    let path = folder("read", &[("maison", &maison)]);
    fs::write(path.join(".DS_Store"), b"\0").unwrap();
    let packs = read_folder(&path).unwrap();
    assert_eq!(packs.len(), 1);
    assert_eq!(packs[0].key, "maison");
    assert_eq!(packs[0].skills[0].version, 2);
    assert_eq!(packs[0].skills[0].content, "# Procedure\n\n1. Suivre.");
    let _ = fs::remove_dir_all(&path);
}

#[test]
fn what_is_not_a_pack_s_folder_is_refused() {
    let missing = std::env::temp_dir().join("mimorya-packs-none-at-all");
    assert!(refused(missing.clone()).contains("illisible"));
    let path = folder("file", &[]);
    fs::write(path.join("maison.json"), MANIFEST_TEXT).unwrap();
    let said = refused(path);
    assert!(
        said.contains("« maison.json » n’est pas un dossier"),
        "{said}"
    );
}

#[test]
fn a_pack_s_files_are_bounded_and_written_in_utf8() {
    let mut stray = maison();
    stray.push(("lisez-moi.txt", b"x"));
    let said = refused(folder("stray", &[("maison", &stray)]));
    assert!(said.contains("lisez-moi.txt"), "{said}");
    let latin = [
        (MANIFEST, MANIFEST_TEXT.as_bytes()),
        ("procedure-maison.md", b"# Proc\xe9dure".as_slice()),
    ];
    let said = refused(folder("latin", &[("maison", &latin)]));
    assert!(
        said.contains("maison/procedure-maison.md : texte UTF-8 attendu"),
        "{said}"
    );
    let heavy = vec![b'#'; usize::try_from(MAX_FILE_BYTES).unwrap() + 1];
    let heavy = [
        (MANIFEST, MANIFEST_TEXT.as_bytes()),
        ("procedure-maison.md", heavy.as_slice()),
    ];
    let said = refused(folder("heavy", &[("maison", &heavy)]));
    assert!(said.contains("plus de 1024 Kio"), "{said}");
    let crowded: Vec<(String, Vec<u8>)> = (0..=MAX_SKILLS_PER_PACK + 1)
        .map(|n| (format!("essai-{n}.md"), b"# Essai".to_vec()))
        .collect();
    let crowded: Vec<(&str, &[u8])> = crowded
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let said = refused(folder("crowded", &[("maison", &crowded)]));
    assert!(said.contains("plus de 21 fichiers"), "{said}");
}

#[test]
fn a_pack_the_platform_refuses_or_too_many_packs_stop_the_start() {
    let unnamed = [(MANIFEST, MANIFEST_TEXT.as_bytes())];
    let said = refused(folder("unnamed", &[("Maison", &unnamed)]));
    assert!(
        said.starts_with("MIMORYA_SKILL_PACKS_DIR : Paquet « Maison »"),
        "{said}"
    );
    let empty: [(&str, &[u8]); 0] = [];
    let names: Vec<String> = (0..=MAX_OPERATOR_PACKS)
        .map(|n| format!("paquet-{n}"))
        .collect();
    let packs: Vec<(&str, Files)> = names
        .iter()
        .map(|name| (name.as_str(), &empty[..]))
        .collect();
    let said = refused(folder("many", &packs));
    assert!(said.contains("plus de 20 paquets dans"), "{said}");
}

#[test]
fn a_stray_file_among_the_packs_is_named_before_they_are_counted() {
    let empty: [(&str, &[u8]); 0] = [];
    let names: Vec<String> = (0..MAX_OPERATOR_PACKS)
        .map(|n| format!("paquet-{n}"))
        .collect();
    let packs: Vec<(&str, Files)> = names
        .iter()
        .map(|name| (name.as_str(), &empty[..]))
        .collect();
    let path = folder("stray-entry", &packs);
    fs::write(path.join("lisez-moi.txt"), b"x").unwrap();
    let said = refused(path);
    assert!(
        said.contains("« lisez-moi.txt » n’est pas un dossier"),
        "{said}"
    );
}

#[test]
fn the_folder_is_read_within_its_whole_weight() {
    // Nine valid packs of 1 Mio each, far below the folder's 8 Mio alone:
    // the eight first spend the folder's budget, the ninth is refused.
    let skill = b"# Procedure\n\n1. Suivre.";
    let padding = usize::try_from(MAX_FILE_BYTES).unwrap() - skill.len() - MANIFEST_TEXT.len();
    let manifest = format!("{MANIFEST_TEXT}{}", " ".repeat(padding));
    let pack = [
        (MANIFEST, manifest.as_bytes()),
        ("procedure-maison.md", skill.as_slice()),
    ];
    let names: Vec<String> = ('a'..='i').map(|n| format!("maison-{n}")).collect();
    let packs: Vec<(&str, Files)> = names
        .iter()
        .map(|name| (name.as_str(), &pack[..]))
        .collect();
    let said = refused(folder("weight", &packs));
    assert!(
        said.starts_with("MIMORYA_SKILL_PACKS_DIR : plus de 8 Mio de fichiers en tout"),
        "{said}"
    );
}
