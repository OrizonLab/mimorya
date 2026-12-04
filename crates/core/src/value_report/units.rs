//! The units the company's « Bilan » shows apart (ADR-246): those where at
//! least five people made a request over the period. The others, the
//! people without a unit and the units since removed are told together,
//! under « Autres », so that no figure stands for one person. Since the
//! company's total less the units shown apart gives « Autres », it holds
//! five people or none: while from one to four are there, the smallest
//! unit shown apart joins them.

use uuid::Uuid;

/// The people a unit needs over the period to be shown apart.
pub const MIN_UNIT_PEOPLE: i64 = 5;

/// The units of `people` (each with the people who made a request there)
/// shown apart, before « Autres » is counted.
pub fn shown_units(people: &[(Uuid, i64)]) -> Vec<Uuid> {
    people
        .iter()
        .filter(|(_, count)| *count >= MIN_UNIT_PEOPLE)
        .map(|(unit, _)| *unit)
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
