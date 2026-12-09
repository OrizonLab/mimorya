//! SCIM 2.0 provisioning of the company's accounts by its identity provider
//! (ADR-183): tokens made, listed and removed by who manages the company's
//! accounts (`tokens.rs`), the company and token a request comes with
//! (`caller.rs`), the accounts read and created (`users.rs`), changed and
//! removed (`changes.rs`), the groups read and created (`groups.rs`),
//! changed and deleted (`group_changes.rs`, ADR-258), and what a token may
//! give through the groups it fills (`group_grants.rs`, ADR-259).

mod caller;
mod changes;
mod group_changes;
mod group_grants;
mod groups;
mod tokens;
mod users;

pub use caller::authenticate;
pub use changes::{patch_scim_user, remove_scim_user, replace_scim_user};
pub use group_changes::{patch_scim_group, remove_scim_group, replace_scim_group};
pub use groups::{add_scim_group, list_scim_groups, read_scim_group, without_members};
pub use tokens::{SCIM_TOKENS, TOKEN_PREFIX};
pub use users::{ScimPage, create_scim_user, list_scim_users, read_scim_user};
