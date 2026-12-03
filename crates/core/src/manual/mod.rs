//! The platform's manual (ADR-228) as its assistant reads it (ADR-241):
//! built into the server from `docs/manuel`, so that the assistant reads
//! the manual of the version that runs, to answer a question on the
//! platform itself. Each page is read once, with its subject from the
//! manual's contents, in the contents' order. The contents' own title,
//! which names the product, is never given, nor does any page name it: an
//! installation carries its own brand (ADR-222).

mod contents;
mod files;
mod page;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

pub use page::{ManualPage, ManualSection};

/// The manual: each page, in the order of its contents.
#[derive(Debug)]
pub struct Manual {
    pages: Vec<ManualPage>,
}

impl Manual {
    pub fn pages(&self) -> &[ManualPage] {
        &self.pages
    }

    /// The page whose key (its path under `docs/manuel`, without `.md`) is `key`.
    pub fn page(&self, key: &str) -> Option<&ManualPage> {
        self.pages.iter().find(|page| page.key == key)
    }
}

/// A page without a title, or that the contents do not list, is left out;
/// the tests read every one, so that none is.
static MANUAL: LazyLock<Manual> = LazyLock::new(|| Manual {
    pages: files::PAGES
        .iter()
        .filter_map(|(key, text)| {
            let subject = contents::subject(files::CONTENTS, key)?;
            ManualPage::read(key, text, subject)
        })
        .collect(),
});

/// The manual built into the server.
pub fn manual() -> &'static Manual {
    &MANUAL
}

/// The key of each page built into the server, read or not, in order.
pub fn page_keys() -> impl Iterator<Item = &'static str> {
    files::PAGES.iter().map(|(key, _)| *key)
}
