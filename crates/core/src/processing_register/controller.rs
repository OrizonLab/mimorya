//! The controller's contact details the operator records for each company
//! it processes data for (RGPD art. 30, 2, a, ADR-244): the company's legal
//! name, its address and a contact, with its representative and its data
//! protection officer when it has them. Each is one visible line, in
//! canonical form, within the bounds of its column.

use crate::DomainError;
use crate::plain_text::{canonical, is_hidden};

/// The contact details of a company, controller of the processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerContact {
    pub legal_name: String,
    pub address: String,
    /// How to reach it: an address, a telephone number.
    pub contact: String,
    /// Its representative in the Union (art. 27), if it has one.
    pub representative: Option<String>,
    /// Its data protection officer (art. 37), if it designated one.
    pub protection_officer: Option<String>,
}

/// What the operator typed, not yet checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactInput {
    pub legal_name: String,
    pub address: String,
    pub contact: String,
    pub representative: Option<String>,
    pub protection_officer: Option<String>,
}

/// Each field, its words and its longest length in characters (the
/// table's).
const LEGAL_NAME: (&str, usize) = ("La raison sociale", 200);
const ADDRESS: (&str, usize) = ("L’adresse", 300);
const CONTACT: (&str, usize) = ("Le contact", 200);
const REPRESENTATIVE: (&str, usize) = ("Le représentant", 300);
const PROTECTION_OFFICER: (&str, usize) = ("Le délégué à la protection des données", 300);

impl ControllerContact {
    /// The contact details `input` gives, or why not.
    pub fn checked(input: ContactInput) -> Result<Self, DomainError> {
        Ok(Self {
            legal_name: line(&input.legal_name, LEGAL_NAME)?,
            address: line(&input.address, ADDRESS)?,
            contact: line(&input.contact, CONTACT)?,
            representative: optional(input.representative, REPRESENTATIVE)?,
            protection_officer: optional(input.protection_officer, PROTECTION_OFFICER)?,
        })
    }
}

fn optional(value: Option<String>, field: (&str, usize)) -> Result<Option<String>, DomainError> {
    value.map(|value| line(&value, field)).transpose()
}

fn line(value: &str, (words, longest): (&str, usize)) -> Result<String, DomainError> {
    let value = canonical(value.trim());
    if value.is_empty() {
        return Err(DomainError::validation(format!("{words} est vide")));
    }
    if value.chars().count() > longest {
        return Err(DomainError::validation(format!(
            "{words} compte au plus {longest} caractères"
        )));
    }
    if value.chars().any(is_hidden) {
        return Err(DomainError::validation(format!(
            "{words} tient sur une ligne, sans caractère invisible"
        )));
    }
    Ok(value)
}
