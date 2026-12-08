//! The risk an MCP server's annotations declare of a tool (ADR-250): what
//! it says it does, read as one of the platform's risks. Annotations are
//! hints a server gives of itself, which the MCP specification tells
//! clients not to trust from a server they do not: the risk read here is
//! never applied, only proposed to an administrator for an application of
//! the catalogue, whose server the platform or its operator chose. Only a
//! hint the server states is read, never a default it leaves unsaid.

use mimorya_core::autonomy::ToolRisk;
use rmcp::model::ToolAnnotations;

/// The risk `annotations` declare, if they state one: read only, or
/// otherwise destructive or merely additive.
pub fn declared_risk(annotations: Option<&ToolAnnotations>) -> Option<ToolRisk> {
    let annotations = annotations?;
    if annotations.read_only_hint == Some(true) {
        // Whether it destroys is meaningless for a tool that only reads.
        return Some(ToolRisk::Read);
    }
    match annotations.destructive_hint? {
        true => Some(ToolRisk::Irreversible),
        false => Some(ToolRisk::Write),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stated_hint_is_read_as_a_risk() {
        let read = ToolAnnotations::new().read_only(true);
        assert_eq!(declared_risk(Some(&read)), Some(ToolRisk::Read));
        // A tool that only reads destroys nothing, whatever else it says.
        let both = ToolAnnotations::new().read_only(true).destructive(true);
        assert_eq!(declared_risk(Some(&both)), Some(ToolRisk::Read));
        let destructive = ToolAnnotations::new().read_only(false).destructive(true);
        assert_eq!(
            declared_risk(Some(&destructive)),
            Some(ToolRisk::Irreversible)
        );
        let additive = ToolAnnotations::new().destructive(false);
        assert_eq!(declared_risk(Some(&additive)), Some(ToolRisk::Write));
    }

    #[test]
    fn a_hint_left_unsaid_proposes_nothing() {
        assert_eq!(declared_risk(None), None);
        assert_eq!(declared_risk(Some(&ToolAnnotations::new())), None);
        let titled = ToolAnnotations::with_title("Lire un fichier");
        assert_eq!(declared_risk(Some(&titled)), None);
        // Not read only, but neither destructive nor additive said: the
        // specification's default is not the server's word.
        let writes = ToolAnnotations::new().read_only(false);
        assert_eq!(declared_risk(Some(&writes)), None);
        let elsewhere = ToolAnnotations::new().idempotent(true).open_world(false);
        assert_eq!(declared_risk(Some(&elsewhere)), None);
    }
}
