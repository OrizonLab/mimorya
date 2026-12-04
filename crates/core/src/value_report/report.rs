//! A period of the « Bilan » drawn from its tallies (ADR-246): its totals,
//! its evolution point by point, its figures by unit (those shown apart,
//! then « Autres ») and by skill, each request counted under the skill
//! that gave it its time (ADR-245).

use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use uuid::Uuid;

use super::figures::{Figures, OutcomeTally};
use super::period::Span;
use super::series::Granularity;

/// The skills the « Bilan » lists, the most used first.
pub const TOP_SKILLS: usize = 10;

/// Requests of one day, with the unit and the skill they had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayTally {
    pub day: NaiveDate,
    pub unit: Option<Uuid>,
    pub skill: Option<Uuid>,
    pub tally: OutcomeTally,
}

/// One point of the evolution, from its first day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub start: NaiveDate,
    pub figures: Figures,
}

/// A period drawn: the units by identifier, `None` for « Autres ».
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drawn {
    pub totals: Figures,
    pub series: Vec<Point>,
    pub units: HashMap<Option<Uuid>, Figures>,
    pub skills: HashMap<Uuid, Figures>,
}

/// `span`, told by `granularity`, from its tallies and what the model cost
/// each day; the units of `shown_units` apart, the others together.
pub fn draw(
    span: &Span,
    granularity: Granularity,
    tallies: &[DayTally],
    costs: &[(NaiveDate, i64)],
    shown_units: &[Uuid],
) -> Drawn {
    let mut drawn = Drawn::default();
    let mut points: BTreeMap<NaiveDate, Figures> = granularity
        .points(span.first_day, span.last_day)
        .into_iter()
        .map(|start| (start, Figures::default()))
        .collect();
    for line in tallies {
        drawn.totals.add(&line.tally);
        let point = granularity.point(line.day, span.first_day);
        points.entry(point).or_default().add(&line.tally);
        let unit = line.unit.filter(|unit| shown_units.contains(unit));
        drawn.units.entry(unit).or_default().add(&line.tally);
        if let Some(skill) = line.skill {
            drawn.skills.entry(skill).or_default().add(&line.tally);
        }
    }
    for (day, micros) in costs {
        drawn.totals.cost_micros += micros;
        let point = granularity.point(*day, span.first_day);
        points.entry(point).or_default().cost_micros += micros;
    }
    drawn.series = points
        .into_iter()
        .map(|(start, figures)| Point { start, figures })
        .collect();
    drawn
}

/// The skills, named, the most used first (then those that saved the
/// most, then by name), `TOP_SKILLS` at most.
pub fn top_skills(mut skills: Vec<(String, Figures)>) -> Vec<(String, Figures)> {
    skills.sort_by(|(a_name, a), (b_name, b)| {
        b.requests
            .cmp(&a.requests)
            .then(b.minutes_saved.cmp(&a.minutes_saved))
            .then(a_name.cmp(b_name))
    });
    skills.truncate(TOP_SKILLS);
    skills
}

/// The units by name, « Autres » (`None`) last: listed, never ranked.
pub fn ordered_units<T>(mut units: Vec<(Option<String>, T)>) -> Vec<(Option<String>, T)> {
    units.sort_by(|(a, _), (b, _)| match (a, b) {
        (Some(a), Some(b)) => a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    units
}
