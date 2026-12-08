//! What creating an event asks of a person's principal at their company's
//! CalDAV server (ADR-205): its scheduling Inbox, which names the agenda
//! for new events (RFC 6638), when there is an agenda to choose; the
//! addresses it is known by, which invite, when there are attendees; both
//! in a single request when both are wanted, and what it said then read
//! by each step that needs it. Asked on the declared server only (the
//! principal is an address of it).

use reqwest_mcp::Url;

use super::Found;
use super::client::CalDav;
use crate::outbound::Cause;

/// What the server may send of a principal.
const PRINCIPAL_LIMIT: usize = 64 * 1024;

/// What the principal is asked: its Inbox, its addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wanted {
    pub inbox: bool,
    pub addresses: bool,
}

impl Wanted {
    pub const INBOX: Self = Self {
        inbox: true,
        addresses: false,
    };
    pub const ADDRESSES: Self = Self {
        inbox: false,
        addresses: true,
    };
    pub const BOTH: Self = Self {
        inbox: true,
        addresses: true,
    };
}

/// What the principal said of what was asked.
#[derive(Debug, Default)]
struct Said {
    inbox: Option<String>,
    addresses: Vec<String>,
}

/// A person's principal on the declared server, and what it said when
/// asked ahead of being read.
pub struct Principal {
    url: Url,
    kept: Option<(Wanted, Result<Said, Cause>)>,
}

impl Principal {
    pub fn new(url: Url) -> Self {
        Self { url, kept: None }
    }

    /// Asks it `wanted` now, in one request: what is read of it later.
    pub async fn ask(&mut self, dav: &CalDav<'_>, wanted: Wanted) {
        self.kept = Some((wanted, asked(dav, &self.url, wanted).await));
    }

    /// Its scheduling Inbox, as an answer names it: from what it said, if
    /// it was asked, or else asked now alone. None if it names none or
    /// failed to say.
    pub async fn inbox(&self, dav: &CalDav<'_>) -> Option<String> {
        match &self.kept {
            Some((wanted, said)) if wanted.inbox => said.as_ref().ok()?.inbox.clone(),
            _ => asked(dav, &self.url, Wanted::INBOX).await.ok()?.inbox,
        }
    }

    /// The addresses it is known by, as an answer names them, or why the
    /// server did not say: from what it said, if it was asked, or else
    /// asked now alone. What it said is then let go.
    pub async fn addresses(&mut self, dav: &CalDav<'_>) -> Result<Vec<String>, Cause> {
        let said = match self.kept.take() {
            Some((wanted, said)) if wanted.addresses => said,
            _ => asked(dav, &self.url, Wanted::ADDRESSES).await,
        };
        said.map(|said| said.addresses)
    }
}

/// `wanted` asked of the principal at `url`, in one request.
async fn asked(dav: &CalDav<'_>, url: &Url, wanted: Wanted) -> Result<Said, Cause> {
    let found = dav
        .ask("PROPFIND", url, "0", properties(wanted), PRINCIPAL_LIMIT)
        .await?;
    Ok(said(found))
}

/// The request for `wanted`.
fn properties(wanted: Wanted) -> String {
    let inbox = if wanted.inbox {
        "<c:schedule-inbox-URL/>"
    } else {
        ""
    };
    let addresses = if wanted.addresses {
        "<c:calendar-user-address-set/>"
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop>
{inbox}{addresses}</d:prop></d:propfind>"#
    )
}

/// What the answer says: the first Inbox any response names, the
/// addresses of its first response (the principal asked).
fn said(found: Vec<Found>) -> Said {
    let inbox = found.iter().find_map(|found| found.inbox.clone());
    let addresses = found
        .into_iter()
        .next()
        .map(|found| found.addresses)
        .unwrap_or_default();
    Said { inbox, addresses }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_wanted_is_asked() {
        let both = properties(Wanted::BOTH);
        assert!(both.contains("<c:schedule-inbox-URL/><c:calendar-user-address-set/>"));
        let inbox = properties(Wanted::INBOX);
        assert!(inbox.contains("schedule-inbox-URL") && !inbox.contains("address-set"));
        let addresses = properties(Wanted::ADDRESSES);
        assert!(addresses.contains("address-set") && !addresses.contains("inbox"));
    }

    #[test]
    fn the_inbox_of_any_response_the_addresses_of_the_first() {
        let found = vec![
            Found {
                addresses: vec!["mailto:paul@exemple.fr".into()],
                ..Found::default()
            },
            Found {
                inbox: Some("/inbox/paul/".into()),
                addresses: vec!["mailto:autre@exemple.fr".into()],
                ..Found::default()
            },
        ];
        let said = said(found);
        assert_eq!(said.inbox.as_deref(), Some("/inbox/paul/"));
        assert_eq!(said.addresses, ["mailto:paul@exemple.fr"]);
        assert!(super::said(Vec::new()).addresses.is_empty());
    }
}
