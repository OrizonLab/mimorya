//! The filters an identity provider sends when it looks for an account or a
//! group (RFC 7644 §3.4.2.2): `userName eq "…"` or `displayName eq "…"`,
//! and `externalId eq "…"`, which Entra ID and Okta send to match one, the
//! attribute and the operator in any case. Anything else is refused
//! (`invalidFilter`), never read loosely: a filter read wrongly would match
//! the wrong account or group.

/// What a provider looks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserFilter {
    /// The account's address, compared without case.
    UserName(String),
    /// The provider's own identifier of the account, compared exactly.
    ExternalId(String),
}

/// Why a filter is refused.
pub const FILTER_REFUSED: &str =
    "Seuls les filtres userName eq \"…\" et externalId eq \"…\" sont acceptés";

/// The filter `filter` asks for, or why it is refused.
pub fn parse_user_filter(filter: &str) -> Result<UserFilter, &'static str> {
    let (attribute, value) = equality(filter).ok_or(FILTER_REFUSED)?;
    if attribute.eq_ignore_ascii_case("userName") {
        Ok(UserFilter::UserName(value))
    } else if attribute.eq_ignore_ascii_case("externalId") {
        Ok(UserFilter::ExternalId(value))
    } else {
        Err(FILTER_REFUSED)
    }
}

/// What a provider looks for among the groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupFilter {
    /// The group's name, compared without case.
    DisplayName(String),
    /// The provider's own identifier of the group, compared exactly.
    ExternalId(String),
}

/// Why a filter on the groups is refused.
pub const GROUP_FILTER_REFUSED: &str =
    "Seuls les filtres displayName eq \"…\" et externalId eq \"…\" sont acceptés";

/// The filter on the groups `filter` asks for, or why it is refused.
pub fn parse_group_filter(filter: &str) -> Result<GroupFilter, &'static str> {
    let (attribute, value) = equality(filter).ok_or(GROUP_FILTER_REFUSED)?;
    if attribute.eq_ignore_ascii_case("displayName") {
        Ok(GroupFilter::DisplayName(value))
    } else if attribute.eq_ignore_ascii_case("externalId") {
        Ok(GroupFilter::ExternalId(value))
    } else {
        Err(GROUP_FILTER_REFUSED)
    }
}

/// The attribute and the value of `attribute eq "value"`, if `filter` is
/// that and nothing else.
pub(super) fn equality(filter: &str) -> Option<(&str, String)> {
    let (attribute, rest) = filter.trim().split_once(char::is_whitespace)?;
    let (operator, value) = rest.trim_start().split_once(char::is_whitespace)?;
    if !operator.eq_ignore_ascii_case("eq") {
        return None;
    }
    // A JSON string, its escapes read as JSON reads them; nothing after it.
    let value = value.trim();
    if !value.starts_with('"') {
        return None;
    }
    let value: String = serde_json::from_str(value).ok()?;
    // A NUL is no text the database holds: no account nor group has one.
    if value.contains('\0') {
        return None;
    }
    Some((attribute, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_entra_id_and_okta_send() {
        assert_eq!(
            parse_user_filter(r#"userName eq "Lea.Martin@neo.example""#),
            Ok(UserFilter::UserName("Lea.Martin@neo.example".into()))
        );
        assert_eq!(
            parse_user_filter(r#"  username  EQ  "a@b.example"  "#),
            Ok(UserFilter::UserName("a@b.example".into()))
        );
        assert_eq!(
            parse_user_filter(r#"externalId eq "5f1c-\"x\"""#),
            Ok(UserFilter::ExternalId("5f1c-\"x\"".into()))
        );
    }

    #[test]
    fn refuses_anything_else_rather_than_read_it_loosely() {
        for filter in [
            "",
            "userName",
            r#"userName eq"#,
            r#"userName ne "a@b.example""#,
            r#"userName co "a""#,
            r#"userName sw "a""#,
            r#"userName eq a@b.example"#,
            r#"userName eq "a@b.example" or userName eq "c@d.example""#,
            r#"userName eq "a@b.example" and active eq true"#,
            r#"emails.value eq "a@b.example""#,
            r#"emails[type eq "work"].value eq "a@b.example""#,
            r#"displayName eq "Léa""#,
            r#"userName eq "unterminated"#,
            r#"userName eq "a\u0000@b.example""#,
        ] {
            assert_eq!(parse_user_filter(filter), Err(FILTER_REFUSED), "{filter}");
        }
    }

    #[test]
    fn reads_the_filters_on_the_groups_and_nothing_else() {
        assert_eq!(
            parse_group_filter(r#"displayName eq "Techniciens Lyon""#),
            Ok(GroupFilter::DisplayName("Techniciens Lyon".into()))
        );
        assert_eq!(
            parse_group_filter(r#"EXTERNALID Eq "8f2c""#),
            Ok(GroupFilter::ExternalId("8f2c".into()))
        );
        for filter in [
            r#"userName eq "a@b.example""#,
            r#"displayName co "Tech""#,
            r#"id eq "8f2c""#,
            r#"displayName eq "A" and members.value eq "x""#,
            r#"members[value eq "x"]"#,
            r#"displayName eq "\u0000""#,
        ] {
            assert_eq!(
                parse_group_filter(filter),
                Err(GROUP_FILTER_REFUSED),
                "{filter}"
            );
        }
    }
}
