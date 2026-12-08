//! A person's agendas at their company's CalDAV server (ADR-205): the
//! declared address itself when it is a calendar; otherwise their calendar
//! home, named by the address or by their principal (RFC 5397, RFC 4791,
//! 6.2.1), or the declared address itself when neither names one, and the
//! calendars of events it holds, ten at most, each said to take new events
//! or not, with the principal owning it on the declared server, if it says
//! (RFC 3744). A home on another server, or a principal elsewhere
//! that must name it, stops the search; any other principal elsewhere is
//! left out. Nothing is sent there. A calendar on another server is left
//! out.

use reqwest_mcp::Url;

use super::client::{CalDav, ELSEWHERE};
use crate::outbound::Cause;

/// The most agendas read.
pub const MAX_AGENDAS: usize = 10;
/// What the server may send while agendas are looked for, per request.
const DISCOVERY_LIMIT: usize = 256 * 1024;
/// What a person with no agenda of events is told.
pub const NO_AGENDA: &str = "Aucun agenda de rendez-vous n’est trouvé pour ce compte";

const ITSELF: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop>
<d:current-user-principal/><d:resourcetype/><d:displayname/>
<c:calendar-home-set/><c:supported-calendar-component-set/><d:current-user-privilege-set/>
</d:prop></d:propfind>"#;
const HOME: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop>
<c:calendar-home-set/></d:prop></d:propfind>"#;
const LISTING: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop>
<d:resourcetype/><d:displayname/><c:supported-calendar-component-set/>
<d:current-user-privilege-set/><d:owner/>
</d:prop></d:propfind>"#;

/// An agenda: where it is, its name, whether the account may add an event
/// there (or the server does not say), the principal owning it, when the
/// server says and names it on the declared server.
#[derive(Debug, Clone)]
pub struct Agenda {
    pub url: Url,
    pub name: Option<String>,
    pub takes_events: bool,
    pub owner: Option<Url>,
}

/// What the search found: the agendas, and the person's principal on the
/// declared server, if the server named one.
pub struct Discovered {
    pub agendas: Vec<Agenda>,
    pub principal: Option<Url>,
}

/// The person's agendas of events.
pub async fn agendas(dav: &CalDav<'_>) -> Result<Vec<Agenda>, Cause> {
    discover(dav).await.map(|found| found.agendas)
}

/// The person's agendas of events, and their principal.
pub async fn discover(dav: &CalDav<'_>) -> Result<Discovered, Cause> {
    let base = dav.base().clone();
    let itself = first(
        dav.ask("PROPFIND", &base, "0", ITSELF.into(), DISCOVERY_LIMIT)
            .await?,
    );
    let principal = itself
        .principal
        .as_deref()
        .and_then(|href| dav.within(href));
    if itself.holds_events() {
        let agenda = Agenda {
            url: base,
            takes_events: itself.takes_events(),
            name: itself.name,
            // The only agenda: whose it is decides nothing.
            owner: None,
        };
        return Ok(Discovered {
            agendas: vec![agenda],
            principal,
        });
    }
    let home = match (itself.home, itself.principal) {
        (Some(home), _) => inside(dav, &home)?,
        (None, Some(principal)) => {
            let principal = inside(dav, &principal)?;
            let found = dav
                .ask("PROPFIND", &principal, "0", HOME.into(), DISCOVERY_LIMIT)
                .await?;
            match found.into_iter().find_map(|found| found.home) {
                Some(home) => inside(dav, &home)?,
                None => base,
            }
        }
        (None, None) => base,
    };
    let listed = dav
        .ask("PROPFIND", &home, "1", LISTING.into(), DISCOVERY_LIMIT)
        .await?;
    let agendas: Vec<Agenda> = listed
        .into_iter()
        .filter(|found| found.holds_events())
        .filter_map(|found| {
            Some(Agenda {
                url: dav.within(&found.href)?,
                takes_events: found.takes_events(),
                owner: found.owner.as_deref().and_then(|href| dav.within(href)),
                name: found.name,
            })
        })
        .take(MAX_AGENDAS)
        .collect();
    if agendas.is_empty() {
        return Err(Cause {
            summary: NO_AGENDA,
            detail: String::new(),
        });
    }
    Ok(Discovered { agendas, principal })
}

/// What the server said of the address asked: its first response.
fn first(found: Vec<super::Found>) -> super::Found {
    found.into_iter().next().unwrap_or_default()
}

/// `href` on the declared server, or the search stops.
fn inside(dav: &CalDav<'_>, href: &str) -> Result<Url, Cause> {
    dav.within(href).ok_or(Cause {
        summary: ELSEWHERE,
        detail: String::new(),
    })
}
