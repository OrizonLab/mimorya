//! Built-in manual tool (ADR-241): the platform's manual, built into the
//! server, as the assistant reads it to answer a question on the platform
//! itself: its contents without a page; a page, or its introduction and
//! the list of its sections when it is long; one section. It is the
//! platform's own text, given to the model as data like any tool's result,
//! and cited as a source. Reading it grants nothing.

use async_trait::async_trait;
use mimorya_core::autonomy::ToolRisk;
use mimorya_core::manual::{ManualPage, manual};
use mimorya_core::tools::{Citation, ToolContext, ToolInfo, ToolResult, TypedTool};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use validator::Validate;

pub const MANUAL_READ: &str = "manual_read";
/// The longest page read whole, in characters: a longer one is read by its
/// sections.
pub const WHOLE_PAGE_CHARS: usize = 20_000;

/// The citation of a page read, labelled with its title.
fn cited(page: &ManualPage) -> Citation {
    Citation::new("manual", page.key).labelled(&page.title)
}

/// Where a page's reading goes on, said to the model.
const BY_SECTIONS: &str =
    "Page longue : la relire avec « section » pour lire l’une de ses sections.";

pub struct ManualRead;

#[derive(Debug, Serialize, Deserialize, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ManualReadInput {
    /// Page à lire, telle que le sommaire la nomme (par exemple « utilisateur/memoire ») ; sans page, le sommaire
    #[validate(length(min = 1, max = 64))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page: Option<String>,
    /// Section de cette page à lire, telle que la page la liste
    #[validate(length(min = 1, max = 120))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    section: Option<String>,
}

#[async_trait]
impl TypedTool for ManualRead {
    type Input = ManualReadInput;

    fn info(&self) -> ToolInfo {
        ToolInfo::new(
            MANUAL_READ,
            "Lecture du manuel",
            "Lit le manuel de la plateforme, écran par écran : pour répondre à une question sur son usage (où trouver un écran ou un réglage, comment faire une tâche, qui y a accès). Sans page, renvoie le sommaire : chaque page et son sujet. Avec une page, la page entière, ou, si elle est longue, la liste de ses sections, à lire avec « section ». Ce qu’une page décrit peut être réservé à d’autres rôles : sa section « Qui y a accès » le dit.",
            ToolRisk::Read,
        )
        .requires(["agent:use"])
    }

    async fn run(&self, input: ManualReadInput, _ctx: &ToolContext) -> anyhow::Result<ToolResult> {
        let Some(key) = input.page else {
            if input.section.is_some() {
                return Ok(ToolResult::error(
                    "Une section se lit avec sa page : donner aussi « page ».",
                ));
            }
            return Ok(contents());
        };
        let Some(page) = manual().page(key.trim()) else {
            return Ok(ToolResult::error(format!(
                "Page « {key} » absente du manuel : lire d’abord son sommaire, sans page."
            )));
        };
        let Some(asked) = input.section else {
            return Ok(whole_or_outline(page));
        };
        let Some(section) = page.section(&asked) else {
            return Ok(ToolResult::error(format!(
                "Section « {asked} » absente de la page « {} ». Ses sections : {}.",
                page.title,
                page.section_titles().join(" ; ")
            )));
        };
        Ok(ToolResult::ok(json!({
            "page": page.key,
            "titre": page.title,
            "section": section.title,
            "texte": section.text,
        }))
        .with_summary(format!(
            "Manuel : « {} », « {} »",
            page.title, section.title
        ))
        .with_citations(vec![cited(page)]))
    }
}

/// The contents: each page, its title and its subject.
fn contents() -> ToolResult {
    let pages: Vec<Value> = manual()
        .pages()
        .iter()
        .map(|page| json!({ "page": page.key, "titre": page.title, "sujet": page.subject }))
        .collect();
    ToolResult::ok(json!({ "sommaire": pages })).with_summary("Sommaire du manuel")
}

/// The page whole, or, when it is long, what leads to its sections.
fn whole_or_outline(page: &ManualPage) -> ToolResult {
    let text = page.text();
    let read = if text.chars().count() <= WHOLE_PAGE_CHARS {
        json!({ "page": page.key, "titre": page.title, "sujet": page.subject, "texte": text })
    } else {
        json!({
            "page": page.key,
            "titre": page.title,
            "sujet": page.subject,
            "introduction": page.introduction,
            "sections": page.section_titles(),
            "lecture": BY_SECTIONS,
        })
    };
    ToolResult::ok(read)
        .with_summary(format!("Manuel : « {} »", page.title))
        .with_citations(vec![cited(page)])
}
