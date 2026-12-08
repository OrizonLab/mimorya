//! How one person reaches the platform, as the export of their own data
//! reads it (ADR-187): their sessions (when, from which address, with what
//! browser; never the token's hash), the identity providers they sign in
//! through and who those say they are, the identifier their company's
//! provider gave them through SCIM and the groups it put them in
//! (ADR-258), and the invitation still awaiting them. Read in the person's company's transaction, for the person alone.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExportedSession {
    pub created_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

/// An identity provider the person signs in through (ADR-063).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExportedSignIn {
    pub provider: String,
    pub kind: String,
    /// Who the provider says the person is.
    pub subject: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: DateTime<Utc>,
}

/// The person's account as the company's identity provider made it through
/// SCIM (ADR-183).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExportedProvisioning {
    pub external_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub removed_at: Option<DateTime<Utc>>,
}

/// A group the company's identity provider put the person in through SCIM
/// (ADR-258): its name, and since when.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExportedScimGroup {
    pub name: String,
    pub created_at: DateTime<Utc>,
}

/// The invitation still awaiting the person (ADR-027): who sent it, when,
/// until when; never its token's hash.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExportedInvitation {
    pub invited_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

pub async fn exported_sessions(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Vec<ExportedSession>> {
    sqlx::query_as(
        "select created_at, last_seen_at, expires_at, revoked_at, host(ip) as ip, user_agent \
         from sessions where user_id = $1 order by created_at, id",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn exported_sign_ins(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Vec<ExportedSignIn>> {
    sqlx::query_as(
        "select p.name as provider, p.kind, i.subject, i.created_at, i.last_used_at \
         from user_identities i \
         join identity_providers p on p.tenant_id = i.tenant_id and p.id = i.provider_id \
         where i.user_id = $1 order by i.created_at, i.id",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn exported_provisioning(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Vec<ExportedProvisioning>> {
    sqlx::query_as(
        "select external_id, created_at, removed_at from scim_accounts \
         where user_id = $1 order by created_at, id",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn exported_scim_groups(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Vec<ExportedScimGroup>> {
    sqlx::query_as(
        "select g.display_name::text as name, m.created_at from scim_group_members m \
         join scim_groups g on g.tenant_id = m.tenant_id and g.id = m.group_id \
         where m.user_id = $1 order by m.created_at, g.id",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn exported_invitation(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Option<ExportedInvitation>> {
    sqlx::query_as(
        "select u.display_name as invited_by, i.created_at, i.expires_at from user_invitations i \
         left join users u on u.tenant_id = i.tenant_id and u.id = i.created_by_user_id \
         where i.user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await
}
