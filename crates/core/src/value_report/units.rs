//! The units and skills the company's « Bilan » shows apart (ADR-246):
//! those where a request was handled for at least five people over the
//! period, counted as people, never as requests. The
//! other units, the people without a unit and the units since removed are
//! told together, under « Autres », so that no line stands for one person.
//! Since the company's total less the units shown apart gives « Autres », it
//! holds five people or none: while from one to four are there, the
//! smallest unit shown apart joins them. A skill fewer people used is not
//! listed, its requests counted in the totals. A unit whose name another
//! unit of the company bears is told by its path in the organisation chart.

use uuid::Uuid;

use crate::authz::OrgTree;

/// The people a unit, or a skill, needs over the period to be shown apart.
pub const MIN_UNIT_PEOPLE: i64 = 5;

/// The units of `people` (each with the people a request was handled for
/// there) shown apart, before « Autres » is counted.
pub fn shown_units(people: &[(Uuid, i64)]) -> Vec<Uuid> {
    enough_people(people)
}

/// The skills of `people` (each with the people whose handled requests it
/// gave their time to) the company's « Bilan » lists.
pub fn shown_skills(people: &[(Uuid, i64)]) -> Vec<Uuid> {
    enough_people(people)
}

fn enough_people(people: &[(Uuid, i64)]) -> Vec<Uuid> {
    people
        .iter()
        .filter(|(_, count)| *count >= MIN_UNIT_PEOPLE)
        .map(|(id, _)| *id)
        .collect()
}

/// Whether `others`, the people told under « Autres », are too few to be
/// told: one to four.
pub fn too_few(others: i64) -> bool {
    others > 0 && others < MIN_UNIT_PEOPLE
}

/// Takes the smallest unit of `shown` back under « Autres »: the one with
/// the fewest people in `people`, the first by its identifier among
/// equals. False when none is left to take.
pub fn fold_smallest(shown: &mut Vec<Uuid>, people: &[(Uuid, i64)]) -> bool {
    let count = |unit: &Uuid| {
        people
            .iter()
            .find(|(id, _)| id == unit)
            .map_or(0, |(_, n)| *n)
    };
    let smallest = shown
        .iter()
        .enumerate()
        .min_by_key(|(_, unit)| (count(unit), **unit))
        .map(|(at, _)| at);
    match smallest {
        Some(at) => {
            shown.remove(at);
            true
        }
        None => false,
    }
}

/// The units shown apart, each by its name, or by its path in `tree` when
/// another unit of the company, shown or not, has the same. A unit no
/// longer in `tree` keeps its name.
pub fn unit_labels(names: &[(Uuid, String)], tree: &OrgTree) -> Vec<(Uuid, String)> {
    let bearing = |name: &str| {
        let shown = names.iter().filter(|(_, other)| other == name).count();
        let known = tree.all().iter().filter(|unit| unit.name == name).count();
        shown.max(known)
    };
    names
        .iter()
        .map(|(id, name)| {
            let shared = bearing(name) > 1;
            let path = if shared {
                tree.path_label(*id)
            } else {
                String::new()
            };
            (*id, if path.is_empty() { name.clone() } else { path })
        })
        .collect()
}
