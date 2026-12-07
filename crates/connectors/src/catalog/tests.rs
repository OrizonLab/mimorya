use super::builtin::FILE;
use super::*;
use crate::mcp::oauth::OAuthHolder;
use crate::outbound::NetworkPolicy;

fn entry(key: &str, prefix: &str) -> CatalogConnector {
    CatalogConnector {
        key: key.into(),
        name: "Application d’essai".into(),
        publisher: "Éditeur d’essai".into(),
        category: CatalogCategory::ProjectManagement,
        summary: "Projets et tâches de l’équipe.".into(),
        url: "https://mcp.example.com/mcp".into(),
        prefix: prefix.into(),
        authorization: CatalogAuthorization::Registered {
            holder: OAuthHolder::Person,
        },
        note: None,
        documentation: "https://docs.example.com/mcp#connexion".into(),
    }
}

fn problem(change: impl FnOnce(&mut CatalogConnector)) -> String {
    let mut changed = entry("essai", "essai");
    change(&mut changed);
    entry_problem(&changed, NetworkPolicy::default()).expect("refused")
}

#[test]
fn every_application_the_platform_ships_is_read_and_passes_its_rules() {
    let read: Vec<CatalogConnector> = serde_json::from_str(FILE).expect("connectors.json reads");
    assert!(!read.is_empty(), "the platform ships applications");
    assert_eq!(Ok(read.clone()), builtin_connectors());
    for application in &read {
        assert_eq!(entry_problem(application, NetworkPolicy::default()), None);
        assert!(
            application.url.starts_with("https://"),
            "{}",
            application.key
        );
    }
    let catalog = ConnectorCatalog::new(Vec::new(), NetworkPolicy::default()).unwrap();
    assert_eq!(catalog.entries().len(), read.len());
    let first = &read[0];
    assert_eq!(catalog.find(&first.key), Some(first));
    assert_eq!(catalog.find("absente"), None);
}

#[test]
fn an_entry_is_well_formed() {
    assert_eq!(
        entry_problem(&entry("essai-2", "essai"), NetworkPolicy::default()),
        None
    );
    assert!(problem(|e| e.key = "Essai".into()).contains("clé"));
    assert!(problem(|e| e.key = "essai--2".into()).contains("clé"));
    assert!(problem(|e| e.key = "a".into()).contains("de 2 à 40"));
    assert!(problem(|e| e.name = " Essai".into()).contains("le nom"));
    assert!(problem(|e| e.publisher = String::new()).contains("l’éditeur"));
    assert!(problem(|e| e.summary = "a".repeat(MAX_SUMMARY_CHARS + 1)).contains("dépasse"));
    assert!(problem(|e| e.summary = "deux\nlignes".into()).contains("contrôle"));
    assert!(problem(|e| e.prefix = "Essai".into()).contains("Préfixe"));
    assert!(problem(|e| e.url = "http://mcp.example.com/mcp".into()).contains("https"));
    assert!(problem(|e| e.url = "https://10.0.0.1/mcp".into()).contains("privé"));
    assert!(
        problem(|e| e.documentation = "http://docs.example.com".into()).contains("documentation")
    );
    assert!(problem(|e| e.documentation = "https://10.0.0.1/".into()).contains("documentation"));
    assert!(problem(|e| e.note = Some(" Rôle requis.".into())).contains("la note"));
    assert!(problem(|e| e.note = Some("a".repeat(MAX_NOTE_CHARS + 1))).contains("dépasse"));
    let steps = "a".repeat(MAX_STEPS_CHARS + 1);
    assert!(
        problem(|e| e.authorization = CatalogAuthorization::Token { steps }).contains("la marche")
    );
}

#[test]
fn what_is_unknown_in_an_entry_is_refused() {
    let mut written = serde_json::to_value(entry("essai", "essai")).unwrap();
    assert_eq!(written["authorization"]["kind"], "registered");
    assert_eq!(written["authorization"]["holder"], "person");
    written["scopes"] = "repo".into();
    assert!(serde_json::from_value::<CatalogConnector>(written).is_err());
    let token = serde_json::json!({ "kind": "token" });
    assert!(serde_json::from_value::<CatalogAuthorization>(token).is_err());
}

#[test]
fn a_token_is_the_company_s_and_comes_with_its_steps() {
    let token = CatalogAuthorization::Token {
        steps: "Créez un jeton.".into(),
    };
    assert_eq!(token.holder(), OAuthHolder::Company);
    assert_eq!(token.steps(), Some("Créez un jeton."));
    let registered = CatalogAuthorization::Registered {
        holder: OAuthHolder::Person,
    };
    assert_eq!(registered.holder(), OAuthHolder::Person);
    assert_eq!(registered.steps(), None);
}

#[test]
fn no_two_applications_share_a_key_or_a_prefix() {
    let shipped = &builtin_connectors().unwrap()[0];
    let same_key = entry(&shipped.key, "autre");
    assert!(
        ConnectorCatalog::new(vec![same_key], NetworkPolicy::default())
            .unwrap_err()
            .contains("clé")
    );
    let same_prefix = entry("autre-cle", &shipped.prefix);
    assert!(
        ConnectorCatalog::new(vec![same_prefix], NetworkPolicy::default())
            .unwrap_err()
            .contains("préfixe")
    );
}

#[test]
fn a_test_s_simulated_server_is_added_where_the_network_allows_it() {
    let mut local = entry("serveur-essai", "essai");
    local.url = "http://127.0.0.1:4107/mcp".into();
    assert!(ConnectorCatalog::new(vec![local.clone()], NetworkPolicy::default()).is_err());
    let private = NetworkPolicy {
        allow_private_network: true,
        ..NetworkPolicy::default()
    };
    let catalog = ConnectorCatalog::new(vec![local.clone()], private).unwrap();
    assert_eq!(catalog.entries().last(), Some(&local));
}
