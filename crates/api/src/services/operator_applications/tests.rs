use std::fs;
use std::path::PathBuf;

use mimorya_connectors::catalog::builtin_connectors;

use super::*;

/// An application of the operator, as its file holds it.
fn application(key: &str, prefix: &str) -> String {
    format!(
        r#"{{
  "key": "{key}",
  "name": "Classeur maison",
  "publisher": "Atelier Nova",
  "category": "files",
  "summary": "Les classeurs de l’atelier : les chercher et les lire.",
  "url": "https://mcp.atelier-nova.example/mcp",
  "prefix": "{prefix}",
  "authorization": {{ "kind": "registered", "holder": "person" }},
  "documentation": "https://docs.atelier-nova.example/mcp"
}}"#
    )
}

/// A folder of this test alone, emptied first: each file's name and bytes.
fn folder(test: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mimorya-apps-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    for (name, bytes) in files {
        fs::write(path.join(name), bytes).unwrap();
    }
    path
}

/// Why the folder `path` makes no catalogue, the folder removed once read.
fn refused(path: PathBuf) -> String {
    let said = format!(
        "{:#}",
        load_catalog(Some(&path), true, Vec::new(), NetworkPolicy::default()).unwrap_err()
    );
    let _ = fs::remove_dir_all(&path);
    said
}

#[test]
fn the_operator_s_applications_come_after_the_platform_s_in_their_order() {
    let classeur = application("classeur-maison", "classeur");
    let agenda = application("agenda-maison", "agenda");
    let path = folder(
        "read",
        &[
            ("classeur-maison.json", classeur.as_bytes()),
            ("agenda-maison.json", agenda.as_bytes()),
            (".DS_Store", b"\0"),
        ],
    );
    let catalog = load_catalog(Some(&path), true, Vec::new(), NetworkPolicy::default()).unwrap();
    let _ = fs::remove_dir_all(&path);
    let platform = builtin_connectors().unwrap().len();
    let keys: Vec<&str> = catalog.entries()[platform..]
        .iter()
        .map(|entry| entry.key.as_str())
        .collect();
    assert_eq!(keys, ["agenda-maison", "classeur-maison"]);
    let added = catalog.find("classeur-maison").unwrap();
    assert_eq!(added.publisher, "Atelier Nova");
}

#[test]
fn a_process_that_serves_no_http_reads_no_folder() {
    let unreadable = Path::new("/nonexistent/mimorya-applications");
    let platform = builtin_connectors().unwrap().len();
    let worker = load_catalog(
        Some(unreadable),
        false,
        Vec::new(),
        NetworkPolicy::default(),
    );
    assert_eq!(worker.unwrap().entries().len(), platform);
    let none = load_catalog(None, true, Vec::new(), NetworkPolicy::default());
    assert_eq!(none.unwrap().entries().len(), platform);
    let api = load_catalog(Some(unreadable), true, Vec::new(), NetworkPolicy::default());
    let said = format!("{:#}", api.unwrap_err());
    assert!(
        said.starts_with(
            "MIMORYA_CONNECTOR_CATALOG_DIR : dossier /nonexistent/mimorya-applications illisible"
        ),
        "{said}"
    );
}

#[test]
fn what_is_not_an_application_s_file_is_refused() {
    let classeur = application("classeur-maison", "classeur");
    let path = folder(
        "stray",
        &[
            ("classeur-maison.json", classeur.as_bytes()),
            ("lisez-moi.txt", b"Mes applications."),
        ],
    );
    let said = refused(path);
    assert!(
        said.contains("« lisez-moi.txt » n’est pas un fichier .json"),
        "{said}"
    );
    // A folder named as an application's file: said before an application
    // read ahead of it, unreadable as it is.
    let path = folder("subfolder", &[("a-classeur.json", b"{")]);
    fs::create_dir(path.join("b-classeur.json")).unwrap();
    let said = refused(path);
    assert!(
        said.contains("« b-classeur.json » n’est pas un fichier .json"),
        "{said}"
    );
}

#[test]
fn a_file_is_bounded_written_in_utf8_and_named_as_its_key() {
    let heavy = vec![b' '; MAX_FILE_BYTES as usize + 1];
    let said = refused(folder("heavy", &[("classeur.json", &heavy)]));
    assert!(said.ends_with("classeur.json : plus de 16 Kio"), "{said}");
    // « é » written in Latin-1.
    let mut latin = application("classeur", "classeur").into_bytes();
    latin.extend_from_slice(b" \xe9");
    let said = refused(folder("latin", &[("classeur.json", &latin)]));
    assert!(
        said.ends_with("classeur.json : texte UTF-8 attendu"),
        "{said}"
    );
    let unknown = application("classeur", "classeur").replace("\"files\"", "\"jardinage\"");
    let said = refused(folder("unknown", &[("classeur.json", unknown.as_bytes())]));
    assert!(
        said.contains("classeur.json : application illisible (unknown variant `jardinage`"),
        "{said}"
    );
    let misnamed = application("classeur-maison", "classeur");
    let said = refused(folder(
        "misnamed",
        &[("classeur.json", misnamed.as_bytes())],
    ));
    assert!(
        said.ends_with(
            "classeur.json : la clé « classeur-maison » n’est pas celle que nomme le fichier, \
             « classeur »"
        ),
        "{said}"
    );
}

#[test]
fn an_application_follows_the_rules_of_the_platform_s() {
    // An address out of the platform's reach, as typed by hand.
    let private = application("classeur", "classeur").replace(
        "https://mcp.atelier-nova.example/mcp",
        "https://10.0.0.8/mcp",
    );
    let said = refused(folder("private", &[("classeur.json", private.as_bytes())]));
    assert!(
        said.starts_with("MIMORYA_CONNECTOR_CATALOG_DIR : « classeur », adresse du serveur : "),
        "{said}"
    );
    // The key or the prefix of a platform's application.
    let github = application("github", "classeur");
    let said = refused(folder("key", &[("github.json", github.as_bytes())]));
    assert_eq!(
        said,
        "MIMORYA_CONNECTOR_CATALOG_DIR : « github » : clé déjà prise dans le catalogue"
    );
    let prefix = application("classeur", "github");
    let said = refused(folder("prefix", &[("classeur.json", prefix.as_bytes())]));
    assert_eq!(
        said,
        "MIMORYA_CONNECTOR_CATALOG_DIR : « classeur » : préfixe « github » déjà pris dans le \
         catalogue"
    );
}

#[test]
fn the_folder_holds_fifty_applications_at_most() {
    let files: Vec<(String, String)> = (0..=MAX_APPLICATIONS)
        .map(|index| {
            let key = format!("classeur-{index:02}");
            let text = application(&key, &format!("classeur{index:02}"));
            (format!("{key}.json"), text)
        })
        .collect();
    let named: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_bytes()))
        .collect();
    let path = folder("many", &named[..MAX_APPLICATIONS]);
    let catalog = load_catalog(Some(&path), true, Vec::new(), NetworkPolicy::default());
    let platform = builtin_connectors().unwrap().len();
    assert_eq!(
        catalog.unwrap().entries().len(),
        platform + MAX_APPLICATIONS
    );
    let _ = fs::remove_dir_all(&path);
    let said = refused(folder("too-many", &named));
    assert!(said.contains("plus de 50 applications dans"), "{said}");
}

#[test]
fn a_refusal_names_the_folder_only_when_it_was_read() {
    let mut github = builtin_connectors().unwrap().remove(0);
    github.name = "Une autre".into();
    let said = format!(
        "{:#}",
        load_catalog(None, true, vec![github.clone()], NetworkPolicy::default()).unwrap_err()
    );
    assert_eq!(
        said,
        format!("« {} » : clé déjà prise dans le catalogue", github.key)
    );
}
