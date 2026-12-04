use super::*;
use crate::llm::LlmUsage;

fn usage(input: u64, output: u64, read: u64, write: u64) -> LlmUsage {
    LlmUsage {
        input_tokens: input,
        output_tokens: output,
        cache_read_tokens: read,
        cache_write_tokens: write,
    }
}

#[test]
fn each_model_is_priced_as_given_its_cache_by_default_from_its_input() {
    let prices = parse_operator_prices(
        " mistral-large-latest=2/6, llama3.1:70b=0/0 ,gpt-5.1=1.25/10/0.125/1.25,",
    )
    .unwrap();
    let models: Vec<&str> = prices.iter().map(|p| p.model.as_str()).collect();
    assert_eq!(models, ["mistral-large-latest", "llama3.1:70b", "gpt-5.1"]);
    let table = PriceTable::with_operator(prices);
    // Cache reads at 10% of the input, writes at 125%, when not given.
    assert_eq!(
        table.cost_micros("mistral-large-latest", &usage(1_000, 100, 1_000, 1_000)),
        Some(2_000 + 600 + 200 + 2_500)
    );
    assert_eq!(
        table.cost_micros("gpt-5.1", &usage(1_000, 100, 1_000, 1_000)),
        Some(1_250 + 1_000 + 125 + 1_250)
    );
    // Free, not unknown: a local model priced at 0 counts as 0.
    assert_eq!(
        table.cost_micros("llama3.1:70b", &usage(1_000, 100, 0, 0)),
        Some(0)
    );
    assert_eq!(table.cost_micros("mistral-small", &usage(1, 1, 0, 0)), None);
    // Built-in prices are still there, and listed apart.
    assert!(table.has("claude-opus-5-5"));
    assert_eq!(table.operator().len(), 3);
    assert!(PriceTable::default().operator().is_empty());
    assert_eq!(parse_operator_prices("").unwrap(), []);
    // A -0 is 0, never shown signed.
    let zero = &parse_operator_prices("local=-0/0").unwrap()[0].price;
    assert!(zero.input_per_mtok.is_sign_positive());
}

#[test]
fn a_model_the_platform_prices_is_refused_dated_or_not() {
    for model in ["claude-opus-5-5", "claude-opus-4-5-20251101", "jev-1.14.0"] {
        let refused = parse_operator_prices(&format!("{model}=1/2")).unwrap_err();
        assert!(
            refused.contains("a déjà le prix de son fournisseur"),
            "{refused}"
        );
        assert!(refused.contains(model), "{refused}");
    }
}

#[test]
fn a_model_priced_twice_is_refused_even_by_its_dated_name() {
    for text in ["a=1/2,a=3/4", "modele=1/2, modele-20260101=1/2"] {
        let refused = parse_operator_prices(text).unwrap_err();
        assert!(
            refused.contains("est tarifé deux fois"),
            "{text}: {refused}"
        );
    }
}

#[test]
fn what_cannot_be_read_is_said_with_the_entry() {
    for (text, said) in [
        ("modele", "modèle=entrée/sortie"),
        ("modele=1", "modèle=entrée/sortie"),
        ("modele=1/2/3", "modèle=entrée/sortie"),
        ("modele=1/2/3/4/5", "modèle=entrée/sortie"),
        ("modele=1/deux", "modèle=entrée/sortie"),
        // A decimal comma splits the entry: its first half lacks its output.
        ("modele=2,5/6", "« modele=2 »"),
        ("=1/2", "nom de modèle"),
        ("modèle=1/2", "nom de modèle"),
        ("mon modele=1/2", "nom de modèle"),
        ("modele=-1/2", "prix de 0 à 1000"),
        ("modele=1/1000.5", "prix de 0 à 1000"),
        ("modele=NaN/2", "prix de 0 à 1000"),
        ("modele=inf/2", "prix de 0 à 1000"),
    ] {
        let refused = parse_operator_prices(text).unwrap_err();
        assert!(refused.contains(said), "{text}: {refused}");
    }
    let long = format!("{}=1/2", "m".repeat(129));
    assert!(parse_operator_prices(&long).is_err());
    let longest = format!("{}=1/2", "m".repeat(128));
    assert!(parse_operator_prices(&longest).is_ok());
}

#[test]
fn at_most_a_hundred_models() {
    let entries = |n: usize| {
        (0..n)
            .map(|i| format!("modele-{i}=1/2"))
            .collect::<Vec<_>>()
            .join(",")
    };
    assert_eq!(parse_operator_prices(&entries(100)).unwrap().len(), 100);
    let refused = parse_operator_prices(&entries(101)).unwrap_err();
    assert!(refused.contains("100 modèles au plus"), "{refused}");
}
