//! SCIM 2.0 (RFC 7643, RFC 7644) as a company's identity provider speaks it
//! to provision its accounts (ADR-183) and its groups (ADR-258): what a
//! filter may ask, what an account or a group sent may hold and what is
//! kept of it, what a change sets. No I/O.

mod changes;
mod filter;
mod group;
mod group_changes;
mod user;

pub use changes::{ChangeRefused, ScimChanges, patch, replacement};
pub use filter::{GroupFilter, UserFilter, parse_group_filter, parse_user_filter};
pub use group::{
    GROUP_NAME_MAX_CHARS, NewScimGroup, ScimGroupFields, UNKNOWN_MEMBER, listed_members,
    read_new_group,
};
pub use group_changes::{GroupChanges, MemberChange, group_patch, group_replacement};
pub use user::{
    EXTERNAL_ID_MAX_CHARS, NewScimUser, ScimUserFields, TITLE_MAX_CHARS, read_new_user,
};
