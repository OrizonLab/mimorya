//! The document tools (ADR-096), on the demo company: a run finds and reads
//! the documents its user may read only, through the agent, each found
//! document cited once; one out of reach answers as absent. Each says its
//! document's type, and a search kept to a type finds no other, nor one out
//! of reach (ADR-254). Their inputs are strict and bounded.

use std::sync::Arc;

use mimorya_agent::testing::{DocumentFixture, InMemoryPorts};
use mimorya_agent::tools::platform::platform_tools;
use mimorya_core::authz::{Actor, Sensitivity};
use mimorya_core::demo::{self, unit, user};
use mimorya_core::documents::{DocumentSpace, DocumentType};
use mimorya_core::tools::{BoundAuthorization, ToolContext, ToolRef, ToolResult};
use serde_json::{Value, json};
use uuid::Uuid;

struct Harness {
    tools: Vec<ToolRef>,
    ctx: ToolContext,
}

impl Harness {
    /// The platform tools of a run of `user_id`, `documents` deposited.
    fn new(user_id: Uuid, documents: &[DocumentFixture]) -> Self {
        let run_id = Uuid::new_v4();
        let ports = InMemoryPorts::new(user_id, run_id);
        for document in documents {
            ports.deposit(document.clone());
        }
        let engine = Arc::new(demo::authorization_engine());
        let subject = Arc::new(demo::subject(user_id));
        let actor = Actor::agent(Some(run_id));
        let engine_ports = ports.ports();
        let ctx = ToolContext {
            tenant_id: subject.tenant_id,
            subject: subject.clone(),
            actor: actor.clone(),
            run_id,
            authz: BoundAuthorization::new(engine, subject, actor),
            deliverables: engine_ports.deliverables.clone(),
            accounts: engine_ports.accounts.clone(),
        };
        let tools = platform_tools(ports.clone(), ports.clone(), ports);
        Self { tools, ctx }
    }

    fn tool(&self, name: &str) -> &ToolRef {
        self.tools.iter().find(|t| t.info().name == name).unwrap()
    }

    async fn call(&self, name: &str, input: Value) -> ToolResult {
        let tool = self.tool(name);
        let input = tool.parse_input(&input).unwrap();
        tool.execute(input, &self.ctx).await.unwrap()
    }
}

fn in_space(title: &str, space: DocumentSpace, text: &str) -> DocumentFixture {
    DocumentFixture {
        space,
        ..DocumentFixture::new(title, &[text])
    }
}

#[tokio::test]
async fn a_run_finds_and_reads_what_its_user_may_read_only() {
    let company = DocumentFixture::new(
        "Charte",
        &[
            "La purge du chauffe-eau est notée.",
            "Second passage.",
            "Rappel : purge du chauffe-eau.",
        ],
    );
    let north = in_space(
        "Nord",
        DocumentSpace::Unit(unit::TEAM_NORTH),
        "Purge du chauffe-eau le lundi.",
    );
    let south = in_space(
        "Sud",
        DocumentSpace::Unit(unit::TEAM_SOUTH),
        "Purge du chauffe-eau le mardi.",
    );
    let priced = DocumentFixture {
        sensitivity: Sensitivity::Confidential,
        ..in_space(
            "Tarifs",
            DocumentSpace::Unit(unit::TECHNICAL),
            "Purge du chauffe-eau : 90 euros.",
        )
    };
    let all = [
        company.clone(),
        north.clone(),
        south.clone(),
        priced.clone(),
    ];
    let lucas = Harness::new(user::LUCAS, &all);

    let found = lucas
        .call("document_search", json!({ "query": "purge chauffe-eau" }))
        .await;
    let documents: Vec<&Value> = found
        .content
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| &hit["document"])
        .collect();
    // Two passages of the charter, one of the North team's.
    assert_eq!(documents.len(), 3, "{}", found.content);
    for id in [company.id, north.id] {
        assert!(documents.contains(&&json!(id)), "{}", found.content);
    }
    // Each document cited once.
    let cited: Vec<&str> = found.citations.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(cited.len(), 2, "{cited:?}");
    for id in [company.id, north.id] {
        assert!(cited.contains(&id.to_string().as_str()), "{cited:?}");
    }

    let read = lucas
        .call("document_read", json!({ "document": company.id }))
        .await;
    assert!(!read.is_error);
    assert_eq!(read.content["total"], 3);
    assert_eq!(read.content["suite"], Value::Null);
    assert_eq!(read.content["passages"][1]["texte"], "Second passage.");
    for absent in [south.id, priced.id, Uuid::new_v4()] {
        let refused = lucas
            .call("document_read", json!({ "document": absent }))
            .await;
        assert!(refused.is_error);
        assert_eq!(
            refused.content,
            json!({ "erreur": "Document introuvable ou non accessible" })
        );
        assert!(refused.citations.is_empty());
    }

    // Marc, over the department, cleared to confidential: all four.
    let marc = Harness::new(user::MARC, &all);
    let found = marc
        .call("document_search", json!({ "query": "purge chauffe-eau" }))
        .await;
    assert_eq!(found.content.as_array().unwrap().len(), 5);
    assert_eq!(found.citations.len(), 4);
}

#[tokio::test]
async fn a_search_kept_to_a_type_finds_no_other_and_each_says_its_type() {
    let contract = DocumentFixture::new(
        "Contrat Dupont",
        &["Entretien de la chaudière : 150 euros."],
    )
    .typed(DocumentType::Contract);
    let quote = DocumentFixture::new(
        "Devis Martin",
        &["Remplacement de la chaudière : 4 000 euros."],
    )
    .typed(DocumentType::Quote);
    let untyped = DocumentFixture::new("Notes", &["Chaudière du dépôt à revoir."]);
    // A contract of the South team, out of Lucas's reach.
    let south = in_space(
        "Contrat Sud",
        DocumentSpace::Unit(unit::TEAM_SOUTH),
        "Entretien de la chaudière du dépôt Sud.",
    )
    .typed(DocumentType::Contract);
    let all = [contract.clone(), quote.clone(), untyped.clone(), south];
    let lucas = Harness::new(user::LUCAS, &all);

    let found = lucas
        .call(
            "document_search",
            json!({ "query": "chaudière", "limit": 10 }),
        )
        .await;
    let typed: Vec<(&Value, &Value)> = (found.content.as_array().unwrap().iter())
        .map(|hit| (&hit["document"], &hit["type"]))
        .collect();
    assert_eq!(typed.len(), 3, "{}", found.content);
    for (id, kind) in [
        (contract.id, json!("contract")),
        (quote.id, json!("quote")),
        (untyped.id, Value::Null),
    ] {
        assert!(typed.contains(&(&json!(id), &kind)), "{}", found.content);
    }

    let contracts = lucas
        .call(
            "document_search",
            json!({ "query": "chaudière", "type": "contract", "limit": 10 }),
        )
        .await;
    let hits = contracts.content.as_array().unwrap();
    assert_eq!(hits.len(), 1, "{}", contracts.content);
    assert_eq!(hits[0]["document"], json!(contract.id));
    assert_eq!(contracts.citations.len(), 1);
    let letters = lucas
        .call(
            "document_search",
            json!({ "query": "chaudière", "type": "letter" }),
        )
        .await;
    assert_eq!(letters.content, json!([]));

    let read = lucas
        .call("document_read", json!({ "document": quote.id }))
        .await;
    assert_eq!(read.content["type"], "quote");
    let read = lucas
        .call("document_read", json!({ "document": untyped.id }))
        .await;
    assert_eq!(read.content["type"], Value::Null);
}

#[tokio::test]
async fn a_document_of_many_passages_is_read_to_its_end() {
    let articles: Vec<String> = (1..=2100).map(|n| format!("Article {n}.")).collect();
    let articles: Vec<&str> = articles.iter().map(String::as_str).collect();
    let rules = DocumentFixture::new("Règlement", &articles);
    let lucas = Harness::new(user::LUCAS, std::slice::from_ref(&rules));
    let read = lucas
        .call(
            "document_read",
            json!({ "document": rules.id, "from": 2050 }),
        )
        .await;
    assert_eq!(read.content["passages"][0]["texte"], "Article 2051.");
    assert_eq!(read.content["suite"], 2055);
    let read = lucas
        .call(
            "document_read",
            json!({ "document": rules.id, "from": 2098 }),
        )
        .await;
    assert_eq!(read.content["passages"][1]["texte"], "Article 2100.");
    assert_eq!(read.content["total"], 2100);
    assert_eq!(read.content["suite"], Value::Null);
}

#[test]
fn their_inputs_are_strict_and_bounded() {
    let h = Harness::new(user::LUCAS, &[]);
    let search = h.tool("document_search");
    let read = h.tool("document_read");
    for refused in [
        json!({ "query": "x" }),
        json!({ "query": "purge", "limit": 11 }),
        json!({ "query": "purge", "limit": 0 }),
        json!({ "query": "purge", "scope": "all" }),
        json!({ "query": "purge", "type": "facture" }),
        json!({ "query": "purge", "type": "Contract" }),
    ] {
        assert!(search.parse_input(&refused).is_err(), "{refused}");
    }
    for refused in [
        json!({ "document": "pas-un-identifiant" }),
        json!({ "document": Uuid::new_v4(), "from": -1 }),
        json!({ "document": Uuid::new_v4(), "all": true }),
    ] {
        assert!(read.parse_input(&refused).is_err(), "{refused}");
    }
    assert!(
        read.parse_input(&json!({ "document": Uuid::new_v4(), "from": 5000 }))
            .is_ok()
    );
    // Each type is asked by its stored name, and described to the model by
    // what it covers, as the decision service is asked it.
    let field = &search.input_schema()["properties"]["type"];
    let described = field["description"].as_str().unwrap();
    assert!(described.starts_with("Ne chercher que dans les documents de ce type : "));
    // What the model is told of documents no person typed.
    assert!(described.ends_with(
        "Seuls les documents dont une personne a réglé le type sont alors cherchés ; sans ce \
         champ, tous"
    ));
    // Within the sentence, each meaning opens in lower case.
    assert!(described.contains("contract (contrat, avenant, conditions générales ou accord"));
    assert!(described.contains("other (aucun des types précédents)"));
    let lowered = described.to_lowercase();
    for kind in DocumentType::ALL {
        let typed = json!({ "query": "purge", "type": kind.as_str() });
        assert!(search.parse_input(&typed).is_ok(), "{typed}");
        let meaning = format!("{} ({})", kind.as_str(), kind.description());
        assert!(lowered.contains(&meaning.to_lowercase()), "{described}");
    }
    for tool in [search, read] {
        assert_eq!(tool.info().required_permissions, ["document:read"]);
    }
}
