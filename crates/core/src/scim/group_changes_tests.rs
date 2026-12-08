use serde_json::json;

use super::*;

const LEA: &str = "6f3a1c2e-0b7d-4e59-9a51-1d2c3b4a5e6f";
const MARC: &str = "0c9d8e7f-6a5b-4c3d-8e2f-1a0b9c8d7e6f";

fn id(value: &str) -> Uuid {
    value.parse().unwrap()
}

fn patched(operations: Value) -> Result<GroupChanges, ChangeRefused> {
    group_patch(operations.as_array().unwrap())
}

#[test]
fn reads_the_operations_entra_id_sends() {
    let changes = patched(json!([
        { "op": "Add", "path": "members", "value": [{ "value": LEA }, { "value": MARC }] },
        { "op": "Remove", "path": "members", "value": [{ "value": MARC }] },
        { "op": "Replace", "path": "displayName", "value": " Techniciens Lyon " },
        { "op": "Add", "path": "externalId", "value": "8f2c" }
    ]));
    assert_eq!(
        changes,
        Ok(GroupChanges {
            display_name: Some("Techniciens Lyon".into()),
            external_id: Some(Some("8f2c".into())),
            members: vec![
                MemberChange::Add(vec![id(LEA), id(MARC)]),
                MemberChange::Remove(vec![id(MARC)]),
            ],
        })
    );
}

#[test]
fn reads_the_operations_okta_sends() {
    let removal = format!("members[value eq \"{MARC}\"]");
    let changes = patched(json!([
        { "op": "replace", "value": { "id": LEA, "displayName": "Direction" } },
        { "op": "add", "path": "members", "value": [{ "value": LEA, "display": "Léa" }] },
        { "op": "remove", "path": removal }
    ]));
    assert_eq!(
        changes,
        Ok(GroupChanges {
            display_name: Some("Direction".into()),
            external_id: None,
            members: vec![
                MemberChange::Add(vec![id(LEA)]),
                MemberChange::Remove(vec![id(MARC)]),
            ],
        })
    );
    // Replaced, or all taken away; the core schema's prefix read.
    let core = "urn:ietf:params:scim:schemas:core:2.0:Group:members";
    assert_eq!(
        patched(json!([
            { "op": "replace", "path": core, "value": [{ "value": LEA }] },
            { "op": "remove", "path": "members" },
            { "op": "remove", "path": "externalId" }
        ])),
        Ok(GroupChanges {
            external_id: Some(None),
            members: vec![
                MemberChange::Replace(vec![id(LEA)]),
                MemberChange::Replace(Vec::new()),
            ],
            ..GroupChanges::default()
        })
    );
}

#[test]
fn a_replacement_sets_what_it_sends() {
    let sent = ScimGroupFields {
        display_name: Some("Direction".into()),
        external_id: None,
        members: Some(vec![LEA.into(), LEA.into()]),
    };
    assert_eq!(
        group_replacement(sent),
        Ok(GroupChanges {
            display_name: Some("Direction".into()),
            external_id: None,
            members: vec![MemberChange::Replace(vec![id(LEA)])],
        })
    );
    assert_eq!(
        group_replacement(ScimGroupFields::default()),
        Ok(GroupChanges::default())
    );
    let nul = ScimGroupFields {
        external_id: Some("a\0".into()),
        ..ScimGroupFields::default()
    };
    assert!(matches!(
        group_replacement(nul),
        Err(ChangeRefused::Value(_))
    ));
}

#[test]
fn refuses_what_cannot_be_read_or_changed() {
    for (operations, refused) in [
        (json!([]), "Syntax"),
        (json!([{ "op": "move", "path": "members" }]), "Syntax"),
        (json!([{ "op": "remove" }]), "Syntax"),
        (
            json!([{ "op": "add", "value": [{ "value": LEA }] }]),
            "Syntax",
        ),
        (
            json!([{ "op": "remove", "path": "members[display eq \"Léa\"]" }]),
            "Syntax",
        ),
        (
            json!([{ "op": "remove", "path": "members[value eq \"x\"" }]),
            "Syntax",
        ),
        (
            json!([{ "op": "add", "path": "members", "value": { "value": LEA } }]),
            "Value",
        ),
        (
            json!([{ "op": "add", "path": "members", "value": [LEA] }]),
            "Value",
        ),
        (
            json!([{ "op": "add", "path": "members", "value": [{ "value": "lea@neo.example" }] }]),
            "Value",
        ),
        (
            json!([{ "op": "replace", "path": "displayName", "value": " " }]),
            "Value",
        ),
        (
            json!([{ "op": "remove", "path": "displayName" }]),
            "Mutability",
        ),
    ] {
        let kind = match patched(operations.clone()) {
            Err(ChangeRefused::Syntax(_)) => "Syntax",
            Err(ChangeRefused::Value(_)) => "Value",
            Err(ChangeRefused::Mutability(_)) => "Mutability",
            Ok(changes) => panic!("{operations}: {changes:?}"),
        };
        assert_eq!(kind, refused, "{operations}");
    }
    // What is not kept is read by no one.
    assert_eq!(
        patched(json!([{ "op": "replace", "path": "urn:x:owner", "value": 5 }])),
        Ok(GroupChanges::default())
    );
}
