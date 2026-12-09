//! What a group cannot be made to give, and by whom (ADR-259): only an
//! administrator who grants roles on the whole company makes a group give
//! one, by the rules of a grant (an administration role on the whole
//! company only, a known role, unit and group, once); never administration
//! permissions they do not hold on the whole company themselves, not even
//! added later to a role a group gives; never on a group they are in. A
//! role or a unit a group gives a role on is not deleted. A company's groups
//! give its own roles, and another company's are not there.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, unit, user};
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::scim::{made, patch_of, send};
use support::{TestApi, TestResponse, companies};
use uuid::Uuid;

/// `role_id` on the whole company.
fn company_wide(role_id: impl serde::Serialize) -> Value {
    json!({ "roleId": role_id, "scope": { "type": "tenant" } })
}

/// `role_id` on the unit `unit_id` and its sub-units.
fn on_unit(role_id: impl serde::Serialize, unit_id: impl serde::Serialize) -> Value {
    json!({
        "roleId": role_id,
        "scope": { "type": "org_unit", "orgUnitId": unit_id, "includeDescendants": true },
    })
}

/// The French reason of a refused response.
fn reason(response: &TestResponse) -> String {
    response.json()["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_who_holds_it_makes_a_group_give_a_role() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let lucas = api.sign_in(user::LUCAS).await;
    let (_, secret) = made(&paul, "Microsoft Entra ID").await;
    let token = Some(secret.as_str());
    let group = json!({ "displayName": "Cadres", "members": [{ "value": user::MARC }] });
    let created = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let roles = format!("/admin/scim/groups/{id}/roles");

    // Without role:manage on the whole company: nothing listed, no member
    // read, nothing given.
    assert_eq!(
        lucas.get("/admin/scim/groups").await.status,
        StatusCode::FORBIDDEN
    );
    let members = format!("/admin/scim/groups/{id}/members");
    assert_eq!(lucas.get(&members).await.status, StatusCode::FORBIDDEN);
    let refused = lucas.post(&roles, company_wide(role::DIRECTOR)).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());

    // By the rules of a grant.
    for (body, status) in [
        (
            on_unit(role::TENANT_ADMIN, unit::TEAM_SOUTH),
            StatusCode::BAD_REQUEST,
        ),
        (company_wide(Uuid::new_v4()), StatusCode::BAD_REQUEST),
        (
            on_unit(role::DIRECTOR, Uuid::new_v4()),
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let refused = paul.post(&roles, body).await;
        assert_eq!(refused.status, status, "{}", refused.text());
    }
    let unknown = format!("/admin/scim/groups/{}/roles", Uuid::new_v4());
    let refused = paul.post(&unknown, company_wide(role::DIRECTOR)).await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    let unknown = format!("/admin/scim/groups/{}/members", Uuid::new_v4());
    let refused = paul.get(&unknown).await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    let given = paul.post(&roles, company_wide(role::DIRECTOR)).await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let twice = paul.post(&roles, company_wide(role::DIRECTOR)).await;
    assert_eq!(twice.status, StatusCode::CONFLICT, "{}", twice.text());

    // Claire grants roles, without the rest of the administration: a
    // business role, yes; the technical administrator's, no.
    let access = paul
        .post(
            "/admin/roles",
            json!({ "name": "Gestion des rôles", "permissions": ["role:manage"] }),
        )
        .await;
    assert_eq!(access.status, StatusCode::CREATED, "{}", access.text());
    let access_role = access.json()["id"].clone();
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            company_wide(&access_role),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let refused = claire.post(&roles, company_wide(role::TENANT_ADMIN)).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    let said = reason(&refused);
    assert!(
        said.contains("audit:read") && said.contains("org:manage"),
        "{said}"
    );
    assert!(
        !said.contains("role:manage") && !said.contains("usage:read"),
        "{said}"
    );
    let business = claire
        .post(&roles, company_wide(role::KNOWLEDGE_MANAGER))
        .await;
    assert_eq!(business.status, StatusCode::CREATED, "{}", business.text());

    // A role a group gives gains no administration permission its editor
    // lacks; on a unit, none at all.
    let reader = paul
        .post(
            "/admin/roles",
            json!({ "name": "Lecture partagée", "permissions": ["memory:read"] }),
        )
        .await;
    let reader = reader.json()["id"].clone();
    let given = paul.post(&roles, company_wide(&reader)).await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let path = format!("/admin/roles/{}", reader.as_str().unwrap());
    let widened = json!({ "permissions": ["memory:read", "audit:read"] });
    let refused = claire.patch(&path, widened.clone()).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    assert!(
        reason(&refused).contains("(audit:read)"),
        "{}",
        refused.text()
    );
    let business = json!({ "permissions": ["memory:read", "document:read"] });
    let changed = claire.patch(&path, business).await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.text());
    let changed = paul.patch(&path, widened).await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.text());
    let scoped = paul
        .post(
            "/admin/roles",
            json!({ "name": "Lecture d’équipe", "permissions": ["memory:read"] }),
        )
        .await;
    let scoped = scoped.json()["id"].clone();
    let given = paul.post(&roles, on_unit(&scoped, unit::TEAM_SOUTH)).await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let scoped_path = format!("/admin/roles/{}", scoped.as_str().unwrap());
    let refused = paul
        .patch(
            &scoped_path,
            json!({ "permissions": ["memory:read", "audit:read"] }),
        )
        .await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert!(
        reason(&refused).contains("1 groupe(s) qui le donnent"),
        "{}",
        refused.text()
    );

    // Not deleted while a group gives it.
    let refused = paul.delete(&scoped_path).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert!(
        reason(&refused).contains("1 groupe(s) qui le donnent"),
        "{}",
        refused.text()
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn nobody_changes_the_roles_of_a_group_they_are_in() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    // The token is Claire's, another technical administrator: a token never
    // puts its own maker in a group that gives roles (`scim_group_role_tokens.rs`).
    let admin = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            company_wide(role::TENANT_ADMIN),
        )
        .await;
    assert_eq!(admin.status, StatusCode::CREATED, "{}", admin.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let (_, secret) = made(&claire, "Okta").await;
    let token = Some(secret.as_str());
    let group = json!({ "displayName": "Support", "members": [{ "value": user::LEA }] });
    let created = send(&api, token, Method::POST, "/Groups", &group).await;
    let id = created.json()["id"].as_str().unwrap().to_string();
    let roles = format!("/admin/scim/groups/{id}/roles");
    let given = paul
        .post(&roles, company_wide(role::KNOWLEDGE_MANAGER))
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let association = given.json()["id"].as_str().unwrap().to_string();

    // Paul in the group: its roles are his.
    let add =
        patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": user::PAUL }] }]));
    let added = send(&api, token, Method::PATCH, &format!("/Groups/{id}"), &add).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let refused = paul.post(&roles, company_wide(role::DIRECTOR)).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    assert!(
        reason(&refused).contains("Vous êtes membre de ce groupe"),
        "{}",
        refused.text()
    );
    let withdraw = format!("/admin/scim/group-roles/{association}");
    let refused = paul.delete(&withdraw).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());

    // A unit a group gives a role on is not deleted until it no longer does.
    let out = patch_of(
        json!([{ "op": "remove", "path": "members", "value": [{ "value": user::PAUL }] }]),
    );
    let removed = send(&api, token, Method::PATCH, &format!("/Groups/{id}"), &out).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    let cell = json!({ "parentId": unit::TECHNICAL, "name": "Cellule support", "type": "team" });
    let cell = paul.post("/admin/org-units", cell).await;
    assert_eq!(cell.status, StatusCode::CREATED, "{}", cell.text());
    let cell = cell.json()["id"].as_str().unwrap().to_string();
    let on_cell = paul.post(&roles, on_unit(role::TEAM_LEAD, &cell)).await;
    assert_eq!(on_cell.status, StatusCode::CREATED, "{}", on_cell.text());
    let cell_path = format!("/admin/org-units/{cell}");
    let refused = paul.delete(&cell_path).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert!(
        reason(&refused).contains("1 groupe(s) qui y donnent un rôle"),
        "{}",
        refused.text()
    );
    let on_cell = on_cell.json()["id"].as_str().unwrap().to_string();
    let withdrawn = paul
        .delete(&format!("/admin/scim/group-roles/{on_cell}"))
        .await;
    assert_eq!(withdrawn.status, StatusCode::OK, "{}", withdrawn.text());
    assert_eq!(paul.delete(&cell_path).await.status, StatusCode::OK);
    assert_eq!(paul.delete(&withdraw).await.status, StatusCode::OK);
    // Claire back to what she held, for the tests that follow.
    let admin = format!(
        "/admin/assignments/{}",
        admin.json()["id"].as_str().unwrap()
    );
    assert_eq!(paul.delete(&admin).await.status, StatusCode::OK);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_company_s_groups_give_its_own_roles_only() {
    let api = TestApi::start().await;
    let address = "jeanne.martin@acme-roles.example";
    let company = companies::create(&api, "acme-roles", address).await;
    let accepted = accept(&api, &company.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, theirs) = made(&jeanne, "Okta Acme").await;
    let (_, ours) = made(&paul, "Entra Néo").await;
    let mut ids = Vec::new();
    for (secret, name) in [(&theirs, "Équipe Acme"), (&ours, "Équipe Néo")] {
        let group = json!({ "displayName": name, "members": [] });
        let created = send(&api, Some(secret), Method::POST, "/Groups", &group).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
        ids.push(created.json()["id"].as_str().unwrap().to_string());
    }
    let (their_group, our_group) = (&ids[0], &ids[1]);
    let their_roles = jeanne.get("/admin/roles").await.json()["roles"].clone();
    let their_member = their_roles
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "member")
        .map(|r| r["id"].clone())
        .expect("their member role");
    let given = jeanne
        .post(
            &format!("/admin/scim/groups/{their_group}/roles"),
            company_wide(&their_member),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let their_association = given.json()["id"].as_str().unwrap().to_string();

    // Not Paul's to read the members of, to give a role to, nor to
    // withdraw, nor to give.
    let refused = paul
        .get(&format!("/admin/scim/groups/{their_group}/members"))
        .await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    let refused = paul
        .post(
            &format!("/admin/scim/groups/{their_group}/roles"),
            company_wide(role::DIRECTOR),
        )
        .await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    let refused = paul
        .delete(&format!("/admin/scim/group-roles/{their_association}"))
        .await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    let refused = paul
        .post(
            &format!("/admin/scim/groups/{our_group}/roles"),
            company_wide(&their_member),
        )
        .await;
    assert_eq!(
        refused.status,
        StatusCode::BAD_REQUEST,
        "{}",
        refused.text()
    );

    // Each lists its own.
    let listed = |groups: Value| -> Vec<String> {
        groups["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["id"].as_str().unwrap().to_string())
            .collect()
    };
    let ours_listed = listed(paul.get("/admin/scim/groups").await.json());
    assert!(ours_listed.contains(our_group) && !ours_listed.contains(their_group));
    let their_listed = jeanne.get("/admin/scim/groups").await.json();
    assert_eq!(
        listed(their_listed.clone()),
        std::slice::from_ref(their_group)
    );
    assert_eq!(
        their_listed["groups"][0]["roles"][0]["id"],
        their_association
    );
}
