//! What the CalDAV server of the tests does with events created there
//! (ADR-205): whether it sends invitations itself (its `DAV` header, RFC
//! 6638), what an account's principal says of what it is asked (its
//! calendar home, the addresses it is known by, its scheduling Inbox), and the
//! calendar objects put into an agenda that takes them, each kept as
//! received; one put over another with `If-None-Match: *` refused. It may
//! refuse what is put with a status, or keep it and never answer.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::answers::{SHARED_PATH, WORK_PATH};
use super::{AGENDA_PATH, CalDavBehaviour};

/// A calendar object put on the server, as received.
#[derive(Debug, Clone)]
pub struct CreatedObject {
    pub path: String,
    pub text: String,
    pub content_type: Option<String>,
    pub if_none_match: Option<String>,
}

/// The calendar objects put on the server.
#[derive(Debug, Clone, Default)]
pub struct Created(Arc<Mutex<Vec<CreatedObject>>>);

impl Created {
    pub fn all(&self) -> Vec<CreatedObject> {
        self.0.lock().expect("created").clone()
    }
}

/// What `OPTIONS` answers: the server's capabilities.
pub fn options(behaviour: CalDavBehaviour) -> Response {
    let dav = match behaviour {
        CalDavBehaviour::NoScheduling => "1, 3, access-control, calendar-access",
        _ => "1, 3, access-control, calendar-access, calendar-auto-schedule",
    };
    let headers = [
        ("DAV", dav),
        (header::ALLOW.as_str(), "OPTIONS, PROPFIND, REPORT, PUT"),
    ];
    (StatusCode::OK, headers).into_response()
}

/// What the principal of `username` says of the properties `asked` (a
/// `PROPFIND`) names: its calendar `home`, its addresses, its scheduling
/// Inbox; nothing else.
pub fn principal_properties(
    behaviour: CalDavBehaviour,
    username: &str,
    home: &str,
    asked: &str,
) -> String {
    let mut said = String::new();
    if asked.contains("calendar-home-set") {
        said.push_str(&format!(
            "<c:calendar-home-set><d:href>{home}</d:href></c:calendar-home-set>"
        ));
    }
    if asked.contains("calendar-user-address-set") {
        said.push_str(&principal_addresses(behaviour, username));
    }
    if asked.contains("schedule-inbox-URL") {
        said.push_str(&scheduling_inbox(behaviour));
    }
    said
}

/// The addresses of the principal of `username`, as a property.
fn principal_addresses(behaviour: CalDavBehaviour, username: &str) -> String {
    let addresses: Vec<String> = match behaviour {
        CalDavBehaviour::Addresses(given) => given.iter().map(|a| (*a).to_string()).collect(),
        _ => vec!["/dav/principals/paul/".into(), format!("mailto:{username}")],
    };
    let hrefs: String = addresses
        .iter()
        .map(|address| format!("<d:href>{address}</d:href>"))
        .collect();
    format!("<c:calendar-user-address-set>{hrefs}</c:calendar-user-address-set>")
}

/// The principal's scheduling Inbox, as a property, when the server names
/// a default agenda.
fn scheduling_inbox(behaviour: CalDavBehaviour) -> String {
    match behaviour {
        CalDavBehaviour::DefaultAgenda(inbox, _) => {
            format!("<c:schedule-inbox-URL><d:href>{inbox}</d:href></c:schedule-inbox-URL>")
        }
        _ => String::new(),
    }
}

/// Whether `path` is a new object in an agenda that takes events.
fn in_agenda(behaviour: CalDavBehaviour, path: &str) -> bool {
    let inside = |agenda: &str| {
        path.strip_prefix(agenda)
            .is_some_and(|name| !name.is_empty() && !name.contains('/'))
    };
    match behaviour {
        CalDavBehaviour::ReadOnly => false,
        CalDavBehaviour::DeclaredIsAgenda | CalDavBehaviour::AgendaWithPrincipalElsewhere(_) => {
            inside("/dav/")
        }
        CalDavBehaviour::DefaultAgenda(..) => inside(AGENDA_PATH) || inside(WORK_PATH),
        CalDavBehaviour::SharedFirst(_) => inside(AGENDA_PATH) || inside(SHARED_PATH),
        _ => inside(AGENDA_PATH),
    }
}

/// A calendar object put at `path`.
pub async fn put(
    created: &Created,
    behaviour: CalDavBehaviour,
    path: &str,
    headers: &HeaderMap,
    text: String,
) -> Response {
    if let CalDavBehaviour::PutRefuses(code) = behaviour {
        return StatusCode::from_u16(code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            .into_response();
    }
    if !in_agenda(behaviour, path) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let given = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(String::from)
    };
    let object = CreatedObject {
        path: path.to_string(),
        text,
        content_type: given(header::CONTENT_TYPE.as_str()),
        if_none_match: given(header::IF_NONE_MATCH.as_str()),
    };
    {
        let mut kept = created.0.lock().expect("created");
        let taken = kept.iter().any(|known| known.path == path);
        if taken && object.if_none_match.as_deref() == Some("*") {
            return StatusCode::PRECONDITION_FAILED.into_response();
        }
        kept.push(object);
    }
    if behaviour == CalDavBehaviour::PutHangs {
        // Kept, and never answered.
        tokio::time::sleep(Duration::from_secs(3600)).await;
    }
    StatusCode::CREATED.into_response()
}
