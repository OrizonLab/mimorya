//! Rules of workspace administration: which permissions only make sense for
//! the whole company, how roles may be assigned, directly or through a
//! group of the identity provider (ADR-259), and how the organisation tree
//! may change. Pure functions; the API applies them and audits.

use uuid::Uuid;

use crate::authz::{AssignmentScope, OrgTree, OrgUnitType, matches_permission};

/// Permissions whose screens and actions cover the whole company: they are
/// only honoured, and only assignable, with a company-wide scope. Granted on a
/// single unit they would still expose every unit (audit, connectors…).
pub const TENANT_WIDE_PERMISSIONS: &[&str] = &[
    "org:manage",
    "user:manage",
    "user:erase",
    "role:manage",
    "policy:manage",
    "connector:manage",
    "skill:manage",
    "settings:manage",
    "retention:manage",
    "memory:manage",
    "audit:read",
    "audit:export",
    "usage:read",
    "compliance:read",
    "value:read",
];

pub fn is_tenant_wide(permission: &str) -> bool {
    TENANT_WIDE_PERMISSIONS.contains(&permission)
}

/// Whether a role (its permission patterns) may only be assigned company-wide.
pub fn requires_tenant_scope(role_permissions: &[String]) -> bool {
    !administration_permissions(role_permissions).is_empty()
}

/// The company-wide permissions (`TENANT_WIDE_PERMISSIONS`) a role's
/// patterns grant, in their order: what makes it an administration role.
pub fn administration_permissions(role_permissions: &[String]) -> Vec<&'static str> {
    TENANT_WIDE_PERMISSIONS
        .iter()
        .copied()
        .filter(|permission| {
            role_permissions
                .iter()
                .any(|pattern| matches_permission(pattern, permission))
        })
        .collect()
}

/// Why a group of the identity provider may not be made to give the
/// administration permissions `given`, a role's or those a change adds to
/// a role a group gives (ADR-259), in French; `None` when it may. Whoever
/// the provider puts in the group holds them, its administrator included:
/// so a group gives no administration permission its administrator does
/// not hold on the whole company (`held`).
pub fn group_grant_problem(given: &[&str], held: impl Fn(&str) -> bool) -> Option<String> {
    let missing: Vec<&str> = given.iter().copied().filter(|p| !held(p)).collect();
    (!missing.is_empty()).then(|| {
        format!(
            "Ce rôle donne des droits d’administration que vous ne détenez pas sur toute \
             l’entreprise ({}). Seul un administrateur qui les détient peut les faire donner \
             par un groupe.",
            missing.join(", ")
        )
    })
}

/// What a SCIM token's maker must hold on the whole company for the token
/// to put accounts in a group that gives roles whose administration
/// permissions are `given` (ADR-259): what it takes to make a group give
/// them, the right to grant roles first.
pub fn token_requirements<'a>(given: &[&'a str]) -> Vec<&'a str> {
    let mut required = vec![GRANT_ROLES];
    required.extend(given.iter().copied().filter(|p| *p != GRANT_ROLES));
    required
}

/// The permission that grants roles, and makes a group give them.
const GRANT_ROLES: &str = "role:manage";

/// The members, among `members`, that a group associated with a role
/// gives it to (ADR-259): those a token put there with the power of its
/// maker, by the rule of an addition (`token_member_problem`). Each member
/// comes with the maker of the token that added it (`None` when unknown:
/// received before it was kept, or its maker's account gone);
/// `held(maker, permission)` says what each maker holds on the whole
/// company now. The others stay members, without the role.
pub fn token_given_members(
    members: &[(Uuid, Option<Uuid>)],
    required: &[&str],
    held: impl Fn(Uuid, &str) -> bool,
) -> Vec<Uuid> {
    members
        .iter()
        .filter(|(member, maker)| {
            let held = |p: &str| maker.is_some_and(|maker| held(maker, p));
            token_member_problem(*maker, &[*member], required, held).is_none()
        })
        .map(|(member, _)| *member)
        .collect()
}

/// Why the accounts `added` to a group that gives roles by a SCIM token do
/// not receive them (ADR-259, ADR-261), in French; `None` when they do. They
/// are members all the same. A token is its maker's (`maker`, `None` once
/// their account is gone), and whoever holds it acts as the identity
/// provider: it gives through groups no more than its maker could make a
/// group give, the permissions `required` (`token_requirements`) held on
/// the whole company now (`held`), and never to its maker, as nobody
/// changes their own rights. The maker added with others gets both
/// reasons, theirs first, when the others lack the roles too.
pub fn token_member_problem(
    maker: Option<Uuid>,
    added: &[Uuid],
    required: &[&str],
    held: impl Fn(&str) -> bool,
) -> Option<String> {
    let Some(maker) = maker else {
        return Some(
            "Ce groupe donne des rôles, et le compte qui a créé ce jeton SCIM n’existe plus : \
             les comptes qu’il y met n’en reçoivent aucun. Créez un autre jeton avec un compte \
             qui attribue ces rôles (role:manage)."
                .to_string(),
        );
    };
    let own = added.contains(&maker).then(|| {
        "Le compte qui a créé ce jeton SCIM ne reçoit pas par lui les rôles de ce groupe : \
         personne ne change ses propres droits. Un autre administrateur peut lui attribuer ces \
         rôles, ou créer le jeton."
            .to_string()
    });
    let missing: Vec<&str> = required.iter().copied().filter(|p| !held(p)).collect();
    let others = added.iter().any(|member| *member != maker);
    let lacking = (others && !missing.is_empty()).then(|| {
        format!(
            "Le compte qui a créé ce jeton SCIM ne détient pas sur toute l’entreprise ce qu’il \
             faut pour faire donner les rôles de ce groupe ({}) : les comptes qu’il y met n’en \
             reçoivent aucun. Créez le jeton avec un compte qui le détient.",
            missing.join(", ")
        )
    });
    match (own, lacking) {
        (Some(own), Some(lacking)) => Some(format!("{own} {lacking}")),
        (own, lacking) => own.or(lacking),
    }
}

/// Why a role assignment is refused, in French; `None` when it is valid.
pub fn assignment_problem(
    role_permissions: &[String],
    scope: &AssignmentScope,
    tree: &OrgTree,
) -> Option<&'static str> {
    match scope {
        AssignmentScope::OrgUnit { org_unit_id, .. } if tree.get(*org_unit_id).is_none() => {
            Some("Unité inconnue")
        }
        AssignmentScope::OrgUnit { .. } | AssignmentScope::Own
            if requires_tenant_scope(role_permissions) =>
        {
            Some("Ce rôle d’administration ne peut être attribué que sur toute l’entreprise")
        }
        _ => None,
    }
}

/// Why `unit` cannot be placed under `new_parent`, in French; `None` when it can.
pub fn move_problem(tree: &OrgTree, unit: Uuid, new_parent: Uuid) -> Option<&'static str> {
    let Some(current) = tree.get(unit) else {
        return Some("Unité inconnue");
    };
    if current.parent_id.is_none() {
        return Some("L’unité racine ne peut pas être déplacée");
    }
    if tree.get(new_parent).is_none() {
        return Some("Unité parente inconnue");
    }
    if tree.is_in_subtree(unit, new_parent) {
        return Some("Une unité ne peut pas être placée sous elle-même ou sous ses sous-unités");
    }
    None
}

/// Why a unit cannot have this type, in French; `None` when it can. The
/// company type belongs to the root, and only to it.
pub fn unit_type_problem(is_root: bool, unit_type: OrgUnitType) -> Option<&'static str> {
    match (is_root, unit_type == OrgUnitType::Company) {
        (true, false) => Some("L’unité racine reste de type « Entreprise »"),
        (false, true) => Some("Le type « Entreprise » est réservé à l’unité racine"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::{self, unit};

    fn perms(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_string()).collect()
    }

    #[test]
    fn administration_roles_are_assignable_company_wide_only() {
        let tree = demo::org_tree();
        let admin = perms(&["user:read", "audit:read"]);
        let on_unit = AssignmentScope::subtree(unit::TEAM_NORTH);
        assert!(assignment_problem(&admin, &on_unit, &tree).is_some());
        assert!(assignment_problem(&admin, &AssignmentScope::Own, &tree).is_some());
        assert_eq!(
            assignment_problem(&admin, &AssignmentScope::Tenant, &tree),
            None
        );
        // Wildcards count: `user:*` covers user:manage.
        assert!(requires_tenant_scope(&perms(&["user:*"])));
        assert!(requires_tenant_scope(&perms(&["*"])));

        let business = perms(&["intervention:read", "planning:apply"]);
        assert_eq!(assignment_problem(&business, &on_unit, &tree), None);
        let unknown = AssignmentScope::subtree(uuid::Uuid::new_v4());
        assert_eq!(
            assignment_problem(&business, &unknown, &tree),
            Some("Unité inconnue")
        );
    }

    #[test]
    fn a_group_gives_no_administration_its_administrator_lacks() {
        // A role's administration permissions, wildcards read.
        assert_eq!(
            administration_permissions(&perms(&["user:*", "intervention:read"])),
            ["user:manage", "user:erase"]
        );
        assert!(administration_permissions(&perms(&["document:write"])).is_empty());
        assert_eq!(
            administration_permissions(&perms(&["*"])).len(),
            TENANT_WIDE_PERMISSIONS.len()
        );

        let held = |p: &str| p == "user:manage";
        assert_eq!(group_grant_problem(&["user:manage"], held), None);
        assert_eq!(group_grant_problem(&[], held), None);
        let problem = group_grant_problem(&["user:manage", "audit:read", "role:manage"], held)
            .expect("refused");
        assert!(problem.contains("(audit:read, role:manage)"), "{problem}");
        assert!(!problem.contains("user:manage"), "{problem}");
    }

    #[test]
    fn a_token_gives_through_groups_no_more_than_its_maker() {
        // The right to grant roles first, then what the group's roles give.
        assert_eq!(token_requirements(&[]), ["role:manage"]);
        assert_eq!(
            token_requirements(&["user:manage", "role:manage"]),
            ["role:manage", "user:manage"]
        );

        let (maker, other) = (Uuid::new_v4(), Uuid::new_v4());
        let required = token_requirements(&["audit:read"]);
        let all = |_: &str| true;
        assert_eq!(
            token_member_problem(Some(maker), &[other], &required, all),
            None
        );
        // Its maker gone, or among those added: no role, whatever they hold.
        let gone = token_member_problem(None, &[other], &required, all).expect("refused");
        assert!(gone.contains("n’existe plus"), "{gone}");
        let own =
            token_member_problem(Some(maker), &[other, maker], &required, all).expect("refused");
        assert!(
            own.contains("personne ne change ses propres droits"),
            "{own}"
        );
        // An account manager only: neither role:manage nor audit:read.
        let accounts = |p: &str| p == "user:manage";
        let missing =
            token_member_problem(Some(maker), &[other], &required, accounts).expect("refused");
        assert!(missing.contains("(role:manage, audit:read)"), "{missing}");
        let roles_only = |p: &str| p == "role:manage";
        let missing =
            token_member_problem(Some(maker), &[other], &required, roles_only).expect("refused");
        assert!(missing.contains("(audit:read)"), "{missing}");
        // Its maker and another, neither receiving them: a reason for each.
        let both =
            token_member_problem(Some(maker), &[maker, other], &required, accounts).expect("both");
        let own_first = both.find("personne ne change ses propres droits");
        let lacking = both.find("(role:manage, audit:read)");
        assert!(
            own_first.is_some() && lacking.is_some() && own_first < lacking,
            "{both}"
        );
        let alone = token_member_problem(Some(maker), &[maker], &required, accounts).expect("own");
        assert!(!alone.contains("role:manage"), "{alone}");
    }

    #[test]
    fn a_group_gives_its_role_to_the_members_a_token_could_put_there() {
        let (admin, manager, unknown) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let (lea, marc, claire) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let members = [
            (lea, Some(admin)),
            (marc, Some(manager)),
            (unknown, None),
            (admin, Some(admin)),
            (claire, Some(manager)),
        ];
        let required = token_requirements(&["audit:read"]);
        // The administrator holds it all, the account manager user:manage.
        let held = |maker: Uuid, p: &str| maker == admin || p == "user:manage";
        assert_eq!(token_given_members(&members, &required, held), [lea]);
        assert_eq!(
            token_given_members(&members, &required, |_, _| true),
            [lea, marc, claire]
        );
    }

    #[test]
    fn refuses_moves_that_would_break_the_tree() {
        let tree = demo::org_tree();
        assert!(move_problem(&tree, unit::COMPANY, unit::TECHNICAL).is_some());
        assert!(move_problem(&tree, unit::TECHNICAL, unit::TEAM_NORTH).is_some());
        assert!(move_problem(&tree, unit::TECHNICAL, unit::TECHNICAL).is_some());
        assert!(move_problem(&tree, unit::TEAM_NORTH, uuid::Uuid::new_v4()).is_some());
        assert_eq!(move_problem(&tree, unit::TEAM_NORTH, unit::DIRECTION), None);
    }

    #[test]
    fn keeps_the_company_type_for_the_root() {
        assert!(unit_type_problem(false, OrgUnitType::Company).is_some());
        assert!(unit_type_problem(true, OrgUnitType::Team).is_some());
        assert_eq!(unit_type_problem(true, OrgUnitType::Company), None);
        assert_eq!(unit_type_problem(false, OrgUnitType::Team), None);
    }
}
