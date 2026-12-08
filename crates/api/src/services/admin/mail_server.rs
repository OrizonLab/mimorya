//! The company's standard mail, declared by its connector administrators
//! (ADR-205): one per company, under the administration lock, each of its
//! servers where the network policy allows, the declaration audited. It
//! holds no secret: each person signs in with their own account. Its
//! servers change one by one (`mail_changed`, for `connector_config`); the
//! accounts linked at it go when its passwords would go to another host,
//! no more than the administrator agreed to (`accounts_let_go`).

use mimorya_connectors::outbound::NetworkPolicy;
use mimorya_connectors::standard_mail::{ImapServer, MAIL_SERVER, MailServerConfig, SmtpServer};
use mimorya_core::DomainError;
use mimorya_db::repositories::connectors::ConnectorInstanceRow;
use mimorya_db::repositories::mail_accounts::delete_mail_accounts_of_connector;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::connector_config::ConfigChanges;
use super::connectors::{ConnectorAdmin, PERMISSION};
use super::link_applications::{Declaration, Declared, declare_once};
use crate::services::AccessContext;

pub struct NewMailServer {
    pub name: String,
    pub config: MailServerConfig,
    pub enabled: bool,
}

/// A change of its servers: `None` keeps each.
#[derive(Default)]
pub struct MailChanges {
    pub imap: Option<ImapServer>,
    pub smtp: Option<SmtpServer>,
    /// `Some(None)` removes its agenda.
    pub caldav: Option<Option<String>>,
    /// How many linked accounts the administrator agreed to let go, should
    /// the change move the mail to another host.
    pub accounts_let_go: u32,
}

impl MailChanges {
    /// What the audit keeps of it: each server it changes, before and
    /// after.
    pub fn audited(&self, stored: &Value) -> Option<Value> {
        let mut changed = Map::new();
        let mut note = |field: &str, after: Value| {
            let before = stored.get(field).cloned().unwrap_or(Value::Null);
            if before != after {
                changed.insert(field.into(), json!({ "before": before, "after": after }));
            }
        };
        if let Some(imap) = &self.imap {
            note("imap", json!(imap));
        }
        if let Some(smtp) = &self.smtp {
            note("smtp", json!(smtp));
        }
        if let Some(caldav) = &self.caldav {
            note("caldav", json!(caldav));
        }
        (!changed.is_empty()).then_some(Value::Object(changed))
    }
}

pub async fn create_mail_server_connector(
    admin: &ConnectorAdmin<'_>,
    access: &AccessContext,
    input: NewMailServer,
) -> anyhow::Result<Uuid> {
    access.require_tenant_wide(PERMISSION)?;
    if let Some(problem) = input.config.problem(admin.connectors.network()) {
        return Err(DomainError::validation(problem).into());
    }
    let config = serde_json::to_value(&input.config)?;
    let declaration = Declaration {
        declared: Declared::MailServer,
        name: input.name,
        enabled: input.enabled,
        config,
        secret: None,
        audited: Map::from_iter([
            ("imap".into(), json!(input.config.imap)),
            ("smtp".into(), json!(input.config.smtp)),
            ("caldav".into(), json!(input.config.caldav)),
            ("writeTools".into(), json!(input.config.write_tools)),
        ]),
    };
    declare_once(admin, access, declaration).await
}

/// Why no token is kept for it, whatever it is.
pub(super) const NO_TOKEN: &str =
    "La messagerie standard n’a pas de jeton : chacun s’y connecte avec son propre compte";

/// The accounts linked at the standard mail that its changed
/// configuration lets go: a password never follows the mail to another
/// host, nor are more accounts let go than the administrator agreed to,
/// the change then refused and its transaction given up (ADR-205). `None`
/// when its servers stay where they were, or for another connector.
pub(super) async fn accounts_let_go(
    tx: &mut PgConnection,
    instance: &ConnectorInstanceRow,
    config: &Value,
    agreed: u32,
) -> anyhow::Result<Option<u64>> {
    if instance.connector_type != MAIL_SERVER || !hosts_moved(&instance.config, config) {
        return Ok(None);
    }
    let removed = delete_mail_accounts_of_connector(tx, instance.id).await?;
    if removed > u64::from(agreed) {
        return Err(accounts_linked(removed).into());
    }
    Ok(Some(removed))
}

/// Whether a change moves the mail to another host, one a person's
/// password would then go to without their having signed in there: the
/// accounts linked at it are let go.
fn hosts_moved(before: &Value, after: &Value) -> bool {
    match (
        MailServerConfig::read(before),
        MailServerConfig::read(after),
    ) {
        (Ok(before), Ok(after)) => before.hosts() != after.hosts(),
        _ => false,
    }
}

/// What a refusal by `accounts_linked` gives as its reason.
const ACCOUNTS_LINKED: &str = "mail_accounts_linked";

/// The refusal of a change that would let go of more linked accounts than
/// the administrator agreed to: how many are linked, read under the
/// administration lock, for the question the administration asks.
fn accounts_linked(linked: u64) -> DomainError {
    DomainError::conflict(format!(
        "Les serveurs où partent les mots de passe changent : {linked} compte(s) relié(s) seraient \
         retirés. Confirmez d’abord leur retrait."
    ))
    .with_details(json!({ "reason": ACCOUNTS_LINKED, "accounts": linked }))
}

/// The configuration once these changes apply, its servers checked again.
pub(super) fn mail_changed(
    mut config: MailServerConfig,
    changes: ConfigChanges,
    network: NetworkPolicy,
) -> Result<Value, DomainError> {
    if changes.url.is_some() {
        return Err(DomainError::validation(
            "La messagerie standard n’a pas d’adresse unique : changez son serveur IMAP, son \
             serveur SMTP ou son agenda CalDAV",
        ));
    }
    if changes.rest.is_some() {
        return Err(DomainError::validation(
            "Seule une API REST a un en-tête de jeton et des opérations",
        ));
    }
    let mail = changes.mail.unwrap_or_default();
    if let Some(imap) = mail.imap {
        config.imap = imap;
    }
    if let Some(smtp) = mail.smtp {
        config.smtp = smtp;
    }
    if let Some(caldav) = mail.caldav {
        config.caldav = caldav;
    }
    if let Some(write_tools) = changes.write_tools {
        config.write_tools = write_tools;
    }
    if let Some(problem) = config.problem(network) {
        return Err(DomainError::validation(problem));
    }
    serde_json::to_value(&config).map_err(|_| DomainError::validation("Déclaration illisible"))
}

#[cfg(test)]
mod tests {
    use mimorya_connectors::standard_mail::SmtpSecurity;

    use super::*;

    fn declared() -> MailServerConfig {
        MailServerConfig {
            imap: ImapServer {
                host: "imap.example.com".into(),
                port: 993,
            },
            smtp: SmtpServer {
                host: "smtp.example.com".into(),
                port: 465,
                security: SmtpSecurity::Tls,
            },
            caldav: None,
            write_tools: false,
        }
    }

    #[test]
    fn the_audit_keeps_each_server_changed_before_and_after() {
        let stored = serde_json::to_value(declared()).unwrap();
        let changes = MailChanges {
            imap: Some(declared().imap),
            smtp: Some(SmtpServer {
                port: 587,
                security: SmtpSecurity::StartTls,
                ..declared().smtp
            }),
            caldav: Some(Some("https://dav.example.com/".into())),
            accounts_let_go: 0,
        };
        assert_eq!(
            changes.audited(&stored).unwrap(),
            json!({
                "smtp": {
                    "before": { "host": "smtp.example.com", "port": 465, "security": "tls" },
                    "after": { "host": "smtp.example.com", "port": 587, "security": "starttls" },
                },
                "caldav": { "before": null, "after": "https://dav.example.com/" },
            })
        );
        let same = MailChanges {
            imap: Some(declared().imap),
            ..MailChanges::default()
        };
        assert_eq!(same.audited(&stored), None);
    }

    #[test]
    fn only_another_host_lets_the_accounts_go() {
        let before = serde_json::to_value(declared()).unwrap();
        let mut ported = declared();
        ported.smtp.port = 587;
        ported.smtp.security = SmtpSecurity::StartTls;
        ported.write_tools = true;
        let ported = serde_json::to_value(ported).unwrap();
        assert!(!hosts_moved(&before, &ported));
        let mut moved = declared();
        moved.imap.host = "mail.example.org".into();
        assert!(hosts_moved(&before, &serde_json::to_value(moved).unwrap()));
        let mut agenda = declared();
        agenda.caldav = Some("https://dav.example.com/".into());
        assert!(hosts_moved(&before, &serde_json::to_value(agenda).unwrap()));
    }

    #[test]
    fn its_servers_change_one_by_one_each_checked() {
        let network = NetworkPolicy::default();
        let moved = ConfigChanges {
            mail: Some(MailChanges {
                caldav: Some(Some("https://dav.example.com/".into())),
                ..MailChanges::default()
            }),
            write_tools: Some(true),
            ..ConfigChanges::default()
        };
        let stored = mail_changed(declared(), moved, network).unwrap();
        assert_eq!(stored["caldav"], "https://dav.example.com/");
        assert_eq!(stored["imap"]["host"], "imap.example.com");
        assert_eq!(stored["writeTools"], true);
        let private = ConfigChanges {
            mail: Some(MailChanges {
                imap: Some(ImapServer {
                    host: "127.0.0.1".into(),
                    port: 993,
                }),
                ..MailChanges::default()
            }),
            ..ConfigChanges::default()
        };
        let refused = mail_changed(declared(), private, network).unwrap_err();
        assert!(refused.message.starts_with("Serveur IMAP"), "{refused:?}");
        let url = ConfigChanges {
            url: Some("https://mail.example.com/".into()),
            ..ConfigChanges::default()
        };
        let refused = mail_changed(declared(), url, network).unwrap_err();
        assert!(refused.message.contains("pas d’adresse unique"));
    }
}
