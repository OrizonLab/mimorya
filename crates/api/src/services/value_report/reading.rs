//! A « Bilan » read and drawn (ADR-246): the period and the one before it,
//! their tallies and costs read in the company's transaction, drawn by the
//! domain (`mimorya_core::value_report`); the company's units shown apart
//! when a request was handled there for five people or more, the others
//! together, five or none (`units.rs`); its skills listed when five people
//! or more had a request handled with them, one's own all of theirs; the
//! units and skills named.

use chrono::{DateTime, Utc};
use mimorya_core::authz::OrgTree;
use mimorya_core::time_saved::RequestOutcome;
use mimorya_core::time_zone::PLATFORM_TIME_ZONE;
use mimorya_core::value_report::{
    DayTally, Drawn, Figures, Granularity, MIN_UNIT_PEOPLE, OutcomeTally, ReportPeriod, Span, draw,
    shown_skills, spans, top_skills,
};
use mimorya_db::TenantTx;
use mimorya_db::repositories::value_report::{
    OutcomeTallyRow, daily_costs, outcome_tallies, skill_names, skill_people,
};
use uuid::Uuid;

use super::units::{unit_lines, units};
use crate::contract::{
    ReportPeriodView, SeriesGranularityView, ValueFigures, ValuePoint, ValueReport, ValueSkill,
};

/// Whose figures a « Bilan » tells.
pub(super) enum Whose<'a> {
    /// The company's, by unit as `tree` names them, at its hourly cost.
    Company {
        hourly_cost: Option<i32>,
        tree: &'a OrgTree,
    },
    /// One person's, theirs alone.
    Person(Uuid),
}

pub(super) async fn report(
    tx: &mut TenantTx,
    whose: Whose<'_>,
    period: ReportPeriodView,
    now: DateTime<Utc>,
) -> anyhow::Result<ValueReport> {
    let chosen = report_period(period);
    let spans = spans(chosen, now);
    let granularity = chosen.granularity();
    let (person, hourly_cost, tree) = match whose {
        Whose::Company { hourly_cost, tree } => (None, hourly_cost, Some(tree)),
        Whose::Person(user_id) => (Some(user_id), None, None),
    };
    let units = match person {
        None => Some(units(tx, &spans.current).await?),
        Some(_) => None,
    };
    let shown = units.as_ref().map_or(&[][..], |u| &u.shown[..]);
    let current = drawn(tx, &spans.current, granularity, person, shown).await?;
    let previous = drawn(tx, &spans.previous, granularity, person, &[]).await?;

    let unit_lines = match (&units, tree) {
        (Some(units), Some(tree)) => Some(unit_lines(tx, tree, units, &current).await?),
        _ => None,
    };
    let skills = skill_lines(tx, &spans.current, person, &current).await?;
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

/// The skills the requests used most: in the company's, those five people
/// or more had a request handled with over `span`, so that no line stands
/// for one person; in
/// one's own, all of one's. A skill left out, or since removed, keeps its
/// requests counted in the totals.
async fn skill_lines(
    tx: &mut TenantTx,
    span: &Span,
    person: Option<Uuid>,
    current: &Drawn,
) -> anyhow::Result<Vec<ValueSkill>> {
    let ids: Vec<Uuid> = match person {
        Some(_) => current.skills.keys().copied().collect(),
        None => shown_skills(&skill_people(tx, span.start, span.end).await?),
    };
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
