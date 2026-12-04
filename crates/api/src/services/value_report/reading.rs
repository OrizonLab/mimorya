//! A « Bilan » read and drawn (ADR-246): the period and the one before it,
//! their tallies and costs read in the company's transaction, drawn by the
//! domain (`mimorya_core::value_report`); the company's units shown apart
//! when five people or more made a request there, the others together,
//! five or none; the units and skills named.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use mimorya_core::time_saved::RequestOutcome;
use mimorya_core::time_zone::PLATFORM_TIME_ZONE;
use mimorya_core::value_report::{
    DayTally, Drawn, Figures, Granularity, MIN_UNIT_PEOPLE, OutcomeTally, ReportPeriod, Span, draw,
    fold_smallest, ordered_units, shown_units, spans, too_few, top_skills,
};
use mimorya_db::TenantTx;
use mimorya_db::repositories::value_report::{
    OutcomeTallyRow, daily_costs, outcome_tallies, people_outside, skill_names, unit_names,
    unit_people,
};
use uuid::Uuid;

use crate::contract::{
    ReportPeriodView, SeriesGranularityView, ValueFigures, ValuePoint, ValueReport, ValueSkill,
    ValueUnit,
};

/// Whose figures a « Bilan » tells.
pub(super) enum Whose {
    /// The company's, by unit, at its hourly cost.
    Company { hourly_cost: Option<i32> },
    /// One person's, theirs alone.
    Person(Uuid),
}

/// The company's units over a period: those shown apart, the people of
/// each, and those of the others together.
struct Units {
    shown: Vec<Uuid>,
    people: HashMap<Uuid, i64>,
    others: i64,
}

pub(super) async fn report(
    tx: &mut TenantTx,
    whose: Whose,
    period: ReportPeriodView,
    now: DateTime<Utc>,
) -> anyhow::Result<ValueReport> {
    let chosen = report_period(period);
    let spans = spans(chosen, now);
    let granularity = chosen.granularity();
    let (person, hourly_cost) = match whose {
        Whose::Company { hourly_cost } => (None, hourly_cost),
        Whose::Person(user_id) => (Some(user_id), None),
    };
    let units = match person {
        None => Some(units(tx, &spans.current).await?),
        Some(_) => None,
    };
    let shown = units.as_ref().map_or(&[][..], |u| &u.shown[..]);
    let current = drawn(tx, &spans.current, granularity, person, shown).await?;
    let previous = drawn(tx, &spans.previous, granularity, person, &[]).await?;

    let unit_lines = match &units {
        Some(units) => Some(unit_lines(tx, units, &current).await?),
        None => None,
    };
    let skills = skill_lines(tx, &current).await?;
    Ok(ValueReport {
        period,
        first_day: spans.current.first_day.to_string(),
        last_day: spans.current.last_day.to_string(),
        previous_first_day: spans.previous.first_day.to_string(),
        previous_last_day: spans.previous.last_day.to_string(),
        hourly_cost_euros: hourly_cost,
        current: figures(&current.totals, hourly_cost),
        previous: figures(&previous.totals, hourly_cost),
        granularity: granularity_view(granularity),
        series: current
            .series
            .iter()
            .map(|point| ValuePoint {
                start: point.start.to_string(),
                requests: point.figures.requests,
                minutes_saved: point.figures.minutes_saved,
                cost_micros: point.figures.cost_micros,
            })
            .collect(),
        units: unit_lines,
        min_unit_people: MIN_UNIT_PEOPLE,
        skills,
    })
}

/// `span`'s requests and costs, drawn; those of `person` alone when named.
async fn drawn(
    tx: &mut TenantTx,
    span: &Span,
    granularity: Granularity,
    person: Option<Uuid>,
    shown: &[Uuid],
) -> anyhow::Result<Drawn> {
    let zone = PLATFORM_TIME_ZONE.name();
    let rows = outcome_tallies(tx, span.start, span.end, zone, person).await?;
    let tallies: Vec<DayTally> = rows.iter().map(day_tally).collect();
    let costs = daily_costs(tx, span.start, span.end, zone, person).await?;
    Ok(draw(span, granularity, &tallies, &costs, shown))
}

fn day_tally(row: &OutcomeTallyRow) -> DayTally {
    DayTally {
        day: row.day,
        unit: row.org_unit_id,
        skill: row.skill_id,
        tally: OutcomeTally {
            outcome: RequestOutcome {
                completed: row.completed,
                actions_refused: i32::from(row.refused),
                feedback_minutes: row.feedback_minutes,
                skill_minutes: row.skill_minutes,
            },
            requests: row.requests,
            actions_approved: row.actions_approved,
            actions_refused: row.actions_refused,
        },
    }
}

/// The units shown apart over `span`; while « Autres » would hold one to
/// four people, the smallest of them joins it.
async fn units(tx: &mut TenantTx, span: &Span) -> anyhow::Result<Units> {
    let people = unit_people(tx, span.start, span.end).await?;
    let mut shown = shown_units(&people);
    loop {
        let others = people_outside(tx, span.start, span.end, &shown).await?;
        if !too_few(others) || !fold_smallest(&mut shown, &people) {
            return Ok(Units {
                shown,
                people: people.into_iter().collect(),
                others,
            });
        }
    }
}

/// The units shown apart, by name, then « Autres » when anyone is there.
async fn unit_lines(
    tx: &mut TenantTx,
    units: &Units,
    current: &Drawn,
) -> anyhow::Result<Vec<ValueUnit>> {
    let names: HashMap<Uuid, String> = unit_names(tx, &units.shown).await?.into_iter().collect();
    let mut lines = Vec::new();
    for unit in &units.shown {
        // A unit removed meanwhile is left out, its requests still in the
        // totals.
        let Some(name) = names.get(unit) else {
            continue;
        };
        let figures = current.units.get(&Some(*unit)).copied().unwrap_or_default();
        let people = units.people.get(unit).copied().unwrap_or(0);
        lines.push((Some(name.clone()), (people, figures)));
    }
    if let Some(figures) = current.units.get(&None) {
        lines.push((None, (units.others, *figures)));
    }
    Ok(ordered_units(lines)
        .into_iter()
        .map(|(name, (people, figures))| ValueUnit {
            name,
            people,
            requests: figures.requests,
            minutes_saved: figures.minutes_saved,
        })
        .collect())
}

/// The skills the requests used most; a skill since removed is no longer
/// listed, its requests still counted in the totals.
async fn skill_lines(tx: &mut TenantTx, current: &Drawn) -> anyhow::Result<Vec<ValueSkill>> {
    let ids: Vec<Uuid> = current.skills.keys().copied().collect();
    let named: Vec<(String, Figures)> = skill_names(tx, &ids)
        .await?
        .into_iter()
        .filter_map(|(id, name)| current.skills.get(&id).map(|f| (name, *f)))
        .collect();
    Ok(top_skills(named)
        .into_iter()
        .map(|(name, figures)| ValueSkill {
            name,
            requests: figures.requests,
            minutes_saved: figures.minutes_saved,
        })
        .collect())
}

fn figures(figures: &Figures, hourly_cost: Option<i32>) -> ValueFigures {
    ValueFigures {
        requests: figures.requests,
        minutes_saved: figures.minutes_saved,
        value_euros: figures.value_euros(hourly_cost),
        cost_micros: figures.cost_micros,
        cost_per_hour_micros: figures.cost_per_hour_micros(),
        estimated_by_answer: figures.estimated_by_answer,
        estimated_by_skill: figures.estimated_by_skill,
        answerable: figures.answerable,
        answered: figures.answered,
        actions_approved: figures.actions_approved,
        actions_refused: figures.actions_refused,
    }
}

fn report_period(period: ReportPeriodView) -> ReportPeriod {
    match period {
        ReportPeriodView::CurrentMonth => ReportPeriod::CurrentMonth,
        ReportPeriodView::PreviousMonth => ReportPeriod::PreviousMonth,
        ReportPeriodView::Quarter => ReportPeriod::Quarter,
        ReportPeriodView::TwelveMonths => ReportPeriod::TwelveMonths,
    }
}

fn granularity_view(granularity: Granularity) -> SeriesGranularityView {
    match granularity {
        Granularity::Day => SeriesGranularityView::Day,
        Granularity::Week => SeriesGranularityView::Week,
        Granularity::Month => SeriesGranularityView::Month,
    }
}
