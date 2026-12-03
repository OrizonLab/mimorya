//! The guided start of a company (ADR-237): the steps of the administration's
//! « Mise en route », in the order the first administrator takes them, each
//! taken by whoever holds its permission on the whole company, and done as
//! the company's state says. Pure functions; the API reads the state.

/// A step of the company's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GettingStartedStep {
    /// The company has a model its conversations may use.
    Model,
    /// Its organisation chart has a unit beneath the company itself.
    Organization,
    /// Another account than the first administrator's.
    Accounts,
    /// Two accounts at least manage the accounts on the whole company.
    SecondAdministrator,
    /// An active skill.
    Skills,
    /// An enabled connector.
    Connectors,
}

/// What the company has, as the steps read it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompanyState {
    pub model: bool,
    pub units: i64,
    /// Accounts not disabled, invited ones included.
    pub accounts: i64,
    /// Accounts holding `user:manage` on the whole company.
    pub account_administrators: usize,
    pub active_skills: i64,
    pub enabled_connectors: i64,
}

impl GettingStartedStep {
    /// Every step, in the order of the administration's first steps.
    pub const ALL: [Self; 6] = [
        Self::Model,
        Self::Organization,
        Self::Accounts,
        Self::SecondAdministrator,
        Self::Skills,
        Self::Connectors,
    ];

    /// The permission, held on the whole company, that takes the step.
    pub fn permission(self) -> &'static str {
        match self {
            Self::Model => "settings:manage",
            Self::Organization => "org:manage",
            Self::Accounts => "user:manage",
            Self::SecondAdministrator => "role:manage",
            Self::Skills => "skill:manage",
            Self::Connectors => "connector:manage",
        }
    }

    /// Whether the company's state says the step is done.
    pub fn done(self, company: &CompanyState) -> bool {
        match self {
            Self::Model => company.model,
            // The company itself is its root unit.
            Self::Organization => company.units > 1,
            Self::Accounts => company.accounts > 1,
            Self::SecondAdministrator => company.account_administrators > 1,
            Self::Skills => company.active_skills > 0,
            Self::Connectors => company.enabled_connectors > 0,
        }
    }

    /// The steps someone holding the permissions `holds` says takes, in
    /// their order.
    pub fn taken_by(holds: impl Fn(&str) -> bool) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|step| holds(step.permission()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_company_has_every_step_to_take() {
        let new = CompanyState {
            units: 1,
            accounts: 1,
            account_administrators: 1,
            ..CompanyState::default()
        };
        assert!(GettingStartedStep::ALL.iter().all(|step| !step.done(&new)));
        let started = CompanyState {
            model: true,
            units: 2,
            accounts: 2,
            account_administrators: 2,
            active_skills: 1,
            enabled_connectors: 1,
        };
        assert!(
            GettingStartedStep::ALL
                .iter()
                .all(|step| step.done(&started))
        );
    }

    #[test]
    fn each_step_is_taken_by_whoever_holds_its_permission() {
        let all = GettingStartedStep::taken_by(|_| true);
        assert_eq!(all, GettingStartedStep::ALL);
        let accounts = GettingStartedStep::taken_by(|p| p == "user:manage");
        assert_eq!(accounts, [GettingStartedStep::Accounts]);
        assert!(GettingStartedStep::taken_by(|p| p == "agent:use").is_empty());
        // Every step's permission is one of the company-wide ones.
        for step in GettingStartedStep::ALL {
            assert!(crate::administration::is_tenant_wide(step.permission()));
        }
    }
}
