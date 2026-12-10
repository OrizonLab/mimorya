//! What the administration reads of a group the identity provider sends
//! (ADR-260): its members, newest first, each with the associations whose
//! role it holds through the group, so that a member left out, which a
//! token put there without the power to give the role (ADR-259), is seen
//! as such; whether the reader is a member, whose roles another
//! administrator sets; and how many groups give each role, which keeps it.
//! Its members' names and addresses are read with the directory's
//! permission too. Filled to its limit, a group's members are listed whole;
//! with one older member more, the list is cut and says so (ADR-238).

use crate::support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, tenant, user};
use serde_json::{Value, json};
use support::accounts::assignment_of;
use support::scim::{adding, group_listed, made, send};
use support::{TestApi, owner_url};
use uuid::Uuid;

/// How many members the administration lists of a group at most.
const LISTED: usize = 200;

/// Adds to the group `group_id` the accounts ranked `from` to `to`, made
/// for it as an operator writes them: each put there `rank` minutes before
/// Marc, the higher the rank, the earlier, whenever this runs.
async fn older_members(group_id: &str, from: i32, to: i32) {
    let owner = sqlx::PgPool::connect(owner_url()).await.unwrap();
    sqlx::query(
        "insert into users (tenant_id, email, display_name, status) \
         select $1, 'membre.' || rank || '@grand-groupe.example', 'Membre ' || rank, 'active' \
         from generate_series($2::int, $3::int) as rank",
    )
    .bind(tenant::ID)
    .bind(from)
    .bind(to)
    .execute(&owner)
    .await
    .unwrap();
    sqlx::query(
        "insert into scim_group_members (tenant_id, group_id, user_id, created_at) \
         select $1, $4::uuid, u.id, marc.created_at - make_interval(mins => rank) \
         from generate_series($2::int, $3::int) as rank join users u \
           on u.tenant_id = $1 and u.email = 'membre.' || rank || '@grand-groupe.example' \
         join scim_group_members marc \
           on marc.tenant_id = $1 and marc.group_id = $4::uuid and marc.user_id = $5",
    )
    .bind(tenant::ID)
    .bind(from)
    .bind(to)
    .bind(group_id)
    .bind(user::MARC)
    .execute(&owner)
    .await
    .unwrap();
    owner.close().await;
}

/// The members `listed` are the most recent of the group, newest first:
/// Marc, put there last, then each member ranked by how early it was.
fn newest_first(listed: &[Value]) {
    assert_eq!(listed.len(), LISTED);
    assert_eq!(listed[0]["id"], json!(user::MARC));
    for (rank, member) in listed.iter().enumerate().skip(1) {
        assert_eq!(member["displayName"], format!("Membre {rank}"));
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_group_s_members_list_says_older_ones_are_left_out() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, secret) = made(&paul, "Microsoft Entra ID").await;
    let group = json!({ "displayName": "Grand groupe", "members": [{ "value": user::MARC }] });
    let created = send(&api, Some(&secret), Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let members = format!("/admin/scim/groups/{id}/members");

    // Filled to its limit: listed whole, Marc, put there last, first.
    older_members(&id, 1, 199).await;
    let read = paul.get(&members).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    let read = read.json();
    assert_eq!(read["cutAt"], Value::Null);
    let listed = read["members"].as_array().unwrap();
    newest_first(listed);

    // One older member more: the list is cut at its limit, that member
    // left out, the group still counting them all.
    older_members(&id, 200, 200).await;
    let read = paul.get(&members).await.json();
    assert_eq!(read["cutAt"], LISTED);
    let listed = read["members"].as_array().unwrap();
    newest_first(listed);
    assert!(listed.iter().all(|m| m["displayName"] != "Membre 200"));
    assert_eq!(group_listed(&paul, &id).await["members"], LISTED + 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_administrator_reads_a_group_s_members_and_what_each_holds() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, paul_secret) = made(&paul, "Microsoft Entra ID").await;
    let paul_token = Some(paul_secret.as_str());

    // Claire manages the company's accounts, and does not grant roles: the
    // members her token puts in a group receive none of its roles.
    let accounts = paul
        .post(
            "/admin/roles",
            json!({ "name": "Gestion des comptes", "permissions": ["user:manage"] }),
        )
        .await;
    assert_eq!(accounts.status, StatusCode::CREATED, "{}", accounts.text());
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            json!({ "roleId": accounts.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let (_, claire_secret) = made(&claire, "Entra ID de Claire").await;

    let group = json!({ "displayName": "Référents", "members": [{ "value": user::HUGO }] });
    let created = send(&api, Some(&claire_secret), Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let added = send(
        &api,
        paul_token,
        Method::PATCH,
        &format!("/Groups/{id}"),
        &adding(user::LUCAS),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let members = format!("/admin/scim/groups/{id}/members");

    // Before any association: both members, the newest first, holding
    // nothing through the group.
    let read = paul.get(&members).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    let read = read.json();
    assert_eq!(read["cutAt"], Value::Null, "{read}");
    let listed: Vec<&Value> = read["members"].as_array().unwrap().iter().collect();
    assert_eq!(listed.len(), 2, "{read}");
    assert_eq!(listed[0]["id"], json!(user::LUCAS), "{read}");
    assert_eq!(listed[1]["id"], json!(user::HUGO), "{read}");
    assert_eq!(
        listed[0]["email"], "lucas.petit@neo-maintenance.example",
        "{read}"
    );
    assert_eq!(listed[0]["status"], "active", "{read}");
    assert!(listed.iter().all(|m| m["roles"] == json!([])), "{read}");

    // The group gives the knowledge manager's role: Lucas, whom Paul's
    // token put there, holds it; Hugo, whom Claire's did, is left out.
    let given = paul
        .post(
            &format!("/admin/scim/groups/{id}/roles"),
            json!({ "roleId": role::KNOWLEDGE_MANAGER, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let association = given.json()["id"].clone();
    let read = paul.get(&members).await.json();
    let roles_of = |member: Uuid| {
        read["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == json!(member))
            .map(|m| m["roles"].clone())
            .unwrap()
    };
    assert_eq!(roles_of(user::LUCAS), json!([association]), "{read}");
    assert_eq!(roles_of(user::HUGO), json!([]), "{read}");
    let shown = group_listed(&paul, &id).await;
    assert_eq!(shown["members"], 2, "{shown}");
    assert_eq!(shown["roles"][0]["holders"], 1, "{shown}");
    assert_eq!(shown["includesYou"], false, "{shown}");

    // The role says a group gives it: it is not deleted while one does.
    let roles = paul.get("/admin/roles").await.json();
    let knowledge = roles["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == json!(role::KNOWLEDGE_MANAGER))
        .cloned()
        .unwrap();
    assert_eq!(knowledge["groups"], 1, "{knowledge}");

    // A group Paul is in says so to him; the others do not.
    let direction = json!({ "displayName": "Direction", "members": [{ "value": user::PAUL }] });
    let created = send(&api, paul_token, Method::POST, "/Groups", &direction).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let direction = created.json()["id"].as_str().unwrap().to_string();
    let shown = group_listed(&paul, &direction).await;
    assert_eq!(shown["includesYou"], true, "{shown}");
    let shown = group_listed(&paul, &id).await;
    assert_eq!(shown["includesYou"], false, "{shown}");

    // Read by who grants roles company-wide only; Claire does not.
    assert_eq!(claire.get(&members).await.status, StatusCode::FORBIDDEN);

    // Granting roles, Claire reads them; without the directory's
    // permission, the names and addresses stay hidden, the groups do not.
    let roles = paul
        .post(
            "/admin/roles",
            json!({ "name": "Gestion des rôles", "permissions": ["role:manage"] }),
        )
        .await;
    assert_eq!(roles.status, StatusCode::CREATED, "{}", roles.text());
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            json!({ "roleId": roles.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let read = claire.get(&members).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    let base = assignment_of(&paul, user::CLAIRE, role::MEMBER).await;
    let withdrawn = paul.delete(&format!("/admin/assignments/{base}")).await;
    assert_eq!(withdrawn.status, StatusCode::OK, "{}", withdrawn.text());
    let claire = api.sign_in(user::CLAIRE).await;
    assert_eq!(
        claire.get("/admin/users").await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(claire.get(&members).await.status, StatusCode::FORBIDDEN);
    assert_eq!(
        claire.get("/admin/scim/groups").await.status,
        StatusCode::OK
    );
}
