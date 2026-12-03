//! What a company's catalog of permissions must show (issue #304, ADR-239):
//! the types of the connectors it has, and every permission its roles, its
//! policies, the policies still proposed to it and its connectors' tool
//! policies name (a domain, `intervention:*`, for a deny policy), so that
//! nothing it set is hidden from whom would change it.

use sqlx::PgConnection;

/// The company's connector types and the permissions it names.
#[derive(Debug, Default)]
pub struct PermissionUses {
    pub connector_types: Vec<String>,
    pub named: Vec<String>,
}

pub async fn permission_uses(conn: &mut PgConnection) -> sqlx::Result<PermissionUses> {
    let connector_types =
        sqlx::query_scalar("select distinct type from connector_instances order by type")
            .fetch_all(&mut *conn)
            .await?;
    // Rules not as the administration writes them (an array instead of an
    // object, a null among the permissions) name nothing, rather than fail
    // the screens where they would be put right.
    let named = sqlx::query_scalar(
        "select distinct permission from ( \
           select unnest(permissions) as permission from roles \
           union all select unnest(permissions) from access_policies \
           union all select unnest(permissions) from policy_proposals \
             where status = 'pending' and expires_at > now() \
           union all select jsonb_array_elements_text(rule -> 'permissions') \
             from connector_instances, jsonb_each(case jsonb_typeof(tool_policies) \
               when 'object' then tool_policies else '{}'::jsonb end) as tool(name, rule) \
             where jsonb_typeof(rule -> 'permissions') = 'array' \
         ) as uses where permission is not null order by permission",
    )
    .fetch_all(conn)
    .await?;
    Ok(PermissionUses {
        connector_types,
        named,
    })
}
