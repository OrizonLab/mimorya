//! The permission catalog: the platform's permissions and those of every
//! connector type. Roles are built from it, and `/auth/me` announces the
//! effective ones among it. What a company's screens offer of it leaves out
//! the permissions of connector types it has none of, unless it names them
//! (issue #304).

use mimorya_connectors::connector_types;
use mimorya_core::authz::{PLATFORM_PERMISSIONS, PermissionInfo, matches_permission};
use mimorya_db::repositories::permission_uses::PermissionUses;

pub fn permission_catalog() -> Vec<PermissionInfo> {
    PLATFORM_PERMISSIONS
        .iter()
        .copied()
        .chain(
            connector_types()
                .iter()
                .flat_map(|c| c.info().permissions.iter().copied()),
        )
        .collect()
}

/// The catalog as a company's screens offer it: the platform's
/// permissions, those of the connector types it has, and any other its
/// roles, policies or tool policies name, so that none it set is hidden.
/// A policy that names a domain (`intervention:*`) names each permission
/// of it; the pattern of every permission, `*`, names no connector's.
pub fn shown_catalog(uses: &PermissionUses) -> Vec<PermissionInfo> {
    let patterns: Vec<&str> = (uses.named.iter().map(String::as_str))
        .filter(|p| *p != "*")
        .collect();
    let named = |permission: &str| patterns.iter().any(|p| matches_permission(p, permission));
    let has = |kind: &str| uses.connector_types.iter().any(|t| t == kind);
    let mut shown: Vec<PermissionInfo> = PLATFORM_PERMISSIONS.to_vec();
    for connector in connector_types() {
        let info = connector.info();
        let installed = has(info.connector_type);
        shown.extend(
            (info.permissions.iter().copied()).filter(|p| installed || named(p.permission)),
        );
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(catalog: &[PermissionInfo]) -> Vec<&'static str> {
        catalog.iter().map(|p| p.permission).collect()
    }

    fn uses(connector_types: &[&str], named: &[&str]) -> PermissionUses {
        PermissionUses {
            connector_types: connector_types.iter().map(|t| (*t).to_owned()).collect(),
            named: named.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn a_connector_s_permissions_are_shown_where_it_is() {
        let none = keys(&shown_catalog(&uses(&["mcp"], &[])));
        assert!(none.contains(&"agent:use"));
        assert!(!none.iter().any(|p| p.starts_with("intervention:")));
        assert!(!none.iter().any(|p| p.starts_with("planning:")));

        let demo = keys(&shown_catalog(&uses(&["demo_interventions"], &[])));
        assert_eq!(demo, keys(&permission_catalog()));
    }

    /// The labels are read on the roles and policies screens: their
    /// apostrophes are typographic, as the interface charter writes them
    /// (docs/REDACTION_INTERFACE.md, issue #305).
    #[test]
    fn every_label_writes_its_apostrophes_as_the_charter_does() {
        let catalog = permission_catalog();
        let straight: Vec<&str> = (catalog.iter().map(|p| p.label))
            .filter(|label| label.contains('\''))
            .collect();
        assert!(straight.is_empty(), "straight apostrophes in {straight:?}");
        assert!(catalog.iter().any(|p| p.label.contains('’')));
    }

    #[test]
    fn a_permission_named_stays_shown_without_its_connector() {
        let kept = keys(&shown_catalog(&uses(&[], &["intervention:read"])));
        assert!(kept.contains(&"intervention:read"));
        assert!(!kept.contains(&"planning:read"));
    }

    #[test]
    fn a_domain_named_keeps_each_of_its_permissions_shown() {
        let kept = keys(&shown_catalog(&uses(&[], &["intervention:*"])));
        assert!(kept.contains(&"intervention:read"));
        assert!(kept.contains(&"intervention:write"));
        assert!(!kept.contains(&"planning:read"));

        let everything = keys(&shown_catalog(&uses(&[], &["*"])));
        assert!(!everything.iter().any(|p| p.starts_with("intervention:")));
    }
}
