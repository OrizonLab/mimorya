//! A joined document's text as it is kept and given to the model
//! (ADR-262): a paged file's pages one after the other, each under its
//! number, so that the model can say where it read something; another's
//! text as read.

use crate::documents::Extracted;

/// The text of `extracted`, whole.
pub fn document_text(extracted: &Extracted) -> String {
    if !extracted.paged {
        return extracted.pages.join("\n\n");
    }
    extracted
        .pages
        .iter()
        .enumerate()
        .map(|(index, page)| format!("[page {}]\n{}", index + 1, page.trim_end()))
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paged_file_numbers_its_pages_and_another_keeps_its_text() {
        let pdf = Extracted {
            pages: vec!["Première\n".into(), "Seconde".into()],
            paged: true,
        };
        assert_eq!(
            document_text(&pdf),
            "[page 1]\nPremière\n\n[page 2]\nSeconde"
        );
        let note = Extracted {
            pages: vec!["# Note\n\nTexte".into()],
            paged: false,
        };
        assert_eq!(document_text(&note), "# Note\n\nTexte");
    }
}
