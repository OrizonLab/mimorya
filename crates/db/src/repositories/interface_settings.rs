//! How each person's interface opens (ADR-231): the administration in its
//! simple view, or its advanced one, and its « Mise en route » shown or
//! hidden (ADR-237); without a row, the simple view, the start shown.

use sqlx::PgConnection;
use uuid::Uuid;

/// How a person's interface opens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct InterfaceChoices {
    pub advanced_administration: bool,
    pub getting_started_hidden: bool,
}

/// How `user_id`'s interface opens, in the company `conn` reads in.
pub async fn interface_choices(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<InterfaceChoices> {
    let chosen: Option<InterfaceChoices> = sqlx::query_as(
        "select advanced_administration, getting_started_hidden \
         from user_interface_settings where user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(chosen.unwrap_or_default())
}

/// Records what `user_id` changes of how their interface opens: `None`
/// keeps what was chosen.
pub async fn change_interface_choices(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    user_id: Uuid,
    advanced: Option<bool>,
    hidden: Option<bool>,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into user_interface_settings \
         (tenant_id, user_id, advanced_administration, getting_started_hidden) \
         values ($1, $2, coalesce($3, false), coalesce($4, false)) \
         on conflict (tenant_id, user_id) do update set \
         advanced_administration = coalesce($3, user_interface_settings.advanced_administration), \
         getting_started_hidden = coalesce($4, user_interface_settings.getting_started_hidden), \
         updated_at = now()",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(advanced)
    .bind(hidden)
    .execute(conn)
    .await?;
    Ok(())
}
