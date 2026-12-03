//! The manual tool (ADR-241): a run reads the platform's manual, built into
//! the server: its contents, a page whole, a long page by its sections, one
//! section; a page or a section it does not hold is said, with what it
//! holds. A page read is cited; its text reaches the model as data, like
//! any tool's result, and is never screened as external content.

mod support;

use mimorya_agent::runtime::{RunOutcome, ScreenVerdict};
use mimorya_agent::testing::{ScriptedReply, ScriptedStep, call, last_tool_results};
use mimorya_agent::tools::platform::{MANUAL_READ, WHOLE_PAGE_CHARS};
use mimorya_core::manual::manual;
use mimorya_core::tools::Citation;
use serde_json::{Value, json};
use support::{Options, setup};

/// What the model was shown of each call, in order, and the run's sources.
async fn read(inputs: Vec<Value>) -> (Vec<String>, Vec<Citation>) {
    let shown = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = shown.clone();
    let steps = vec![
        ScriptedStep::calls(
            "",
            inputs
                .into_iter()
                .map(|input| call(MANUAL_READ, input))
                .collect(),
        ),
        ScriptedStep::dynamic(move |request| {
            let results = last_tool_results(request);
            *kept.lock().unwrap() = results.into_iter().map(|r| r.content).collect();
            ScriptedReply::text("D’après le manuel.")
        }),
    ];
    let options = Options {
        platform: Some(Vec::new()),
        ..Options::default()
    };
    let h = setup(steps, options);
    h.ports.screen_says(ScreenVerdict::Suspect);
    let RunOutcome::Completed { checkpoint, .. } = h.start().await else {
        panic!("expected an answer")
    };
    // The platform's own text: never screened as external content.
    assert!(h.ports.screened().is_empty());
    let shown = shown.lock().unwrap().clone();
    (shown, checkpoint.evidence)
}

/// The data within the envelope a result reaches the model in.
fn data(shown: &str) -> Value {
    let open = format!("<donnees_outil source=\"{MANUAL_READ}\" fiabilite=\"non_fiable\">\n");
    let inside = shown
        .strip_prefix(&open)
        .unwrap_or_else(|| panic!("not given as data: {shown}"));
    let (inside, _) = inside.split_once("\n</donnees_outil>").unwrap();
    serde_json::from_str(inside).unwrap()
}

#[tokio::test]
async fn the_contents_then_a_page_whole_cited() {
    let (shown, evidence) = read(vec![json!({}), json!({ "page": "utilisateur/memoire" })]).await;

    let contents = data(&shown[0]);
    let pages = contents["sommaire"].as_array().unwrap();
    assert_eq!(pages.len(), manual().pages().len());
    assert_eq!(
        pages[0],
        json!({
            "page": "utilisateur/prise-en-main",
            "titre": "Prise en main",
            "sujet": manual().pages()[0].subject,
        })
    );
    // Its own title, which names the product, is never given.
    assert!(!shown[0].contains("Mimorya"), "{}", shown[0]);

    let page = data(&shown[1]);
    assert_eq!(page["titre"], "Mémoire");
    let text = page["texte"].as_str().unwrap();
    assert!(text.contains("## Qui y a accès"), "{text}");
    assert!(!text.contains("## Références"), "{text}");
    assert_eq!(
        evidence,
        [Citation::new("manual", "utilisateur/memoire").labelled("Mémoire")]
    );
}

#[tokio::test]
async fn a_long_page_is_read_by_its_sections() {
    let long = (manual().pages().iter())
        .find(|page| page.text().chars().count() > WHOLE_PAGE_CHARS)
        .expect("a page of the manual is long");
    let first = &long.sections[0];
    let asked = first.title.to_uppercase();
    let (shown, evidence) = read(vec![
        json!({ "page": long.key }),
        json!({ "page": long.key, "section": asked }),
    ])
    .await;

    let outline = data(&shown[0]);
    assert!(outline.get("texte").is_none(), "{outline}");
    assert_eq!(outline["introduction"], json!(long.introduction));
    assert_eq!(outline["sections"], json!(long.section_titles()));
    assert!(outline["lecture"].as_str().unwrap().contains("« section »"));

    let section = data(&shown[1]);
    assert_eq!(section["section"], json!(first.title));
    assert_eq!(section["texte"], json!(first.text));
    // Each read cites the page (the conversation shows each source once).
    let page = Citation::new("manual", long.key).labelled(&long.title);
    assert_eq!(evidence, [page.clone(), page]);
}

#[tokio::test]
async fn a_page_or_a_section_it_does_not_hold_is_said() {
    let (shown, evidence) = read(vec![
        json!({ "page": "administration/inconnue" }),
        json!({ "page": "administration/roles", "section": "Inconnue" }),
        json!({ "section": "Qui y a accès" }),
    ])
    .await;
    assert!(shown[0].contains("absente du manuel"), "{}", shown[0]);
    assert!(shown[0].contains("sommaire"), "{}", shown[0]);
    // The sections it holds, to read one.
    assert!(
        shown[1].contains("Section « Inconnue » absente"),
        "{}",
        shown[1]
    );
    assert!(shown[1].contains("Créer un rôle"), "{}", shown[1]);
    assert!(shown[2].contains("donner aussi « page »"), "{}", shown[2]);
    assert!(evidence.is_empty(), "{evidence:?}");
}

#[tokio::test]
async fn its_input_is_strict_and_bounded() {
    let (shown, _) = read(vec![
        json!({ "page": "utilisateur/memoire", "query": "x" }),
        json!({ "page": "x".repeat(65) }),
        json!({ "page": "" }),
    ])
    .await;
    for refused in &shown {
        assert!(!refused.contains("\"texte\""), "{refused}");
    }
}
