//! The company's units in its « Bilan » (ADR-246): those shown apart, when
//! a request was handled there for five people or more over the period,
//! the others together under « Autres », five people or none; each unit
//! named, by its path in the organisation chart when another unit of the
//! company, shown or not, has the same name.

use std::collections::HashMap;

use mimorya_core::authz::OrgTree;
use mimorya_core::value_report::{
    Drawn, Span, fold_smallest, ordered_units, shown_units, too_few, unit_labels,
};
use mimorya_db::TenantTx;
use mimorya_db::repositories::value_report::{people_outside, unit_names, unit_people};
use uuid::Uuid;

use crate::contract::ValueUnit;

/// The company's units over a period: those shown apart, the people of
/// each, and those of the others together.
pub(super) struct Units {
    pub(super) shown: Vec<Uuid>,
    people: HashMap<Uuid, i64>,
    others: i64,
}

/// The units shown apart over `span`; while « Autres » would hold one to
/// four people, the smallest of them joins it.
pub(super) async fn units(tx: &mut TenantTx, span: &Span) -> anyhow::Result<Units> {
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

/// The units shown apart, by name, then « Autres » when a request was
/// handled there: requests that all failed or were stopped add no line.
pub(super) async fn unit_lines(
    tx: &mut TenantTx,
    tree: &OrgTree,
    units: &Units,
    current: &Drawn,
) -> anyhow::Result<Vec<ValueUnit>> {
    // A unit removed meanwhile is left out, its requests still in the
    // totals.
    let names = unit_names(tx, &units.shown).await?;
    let mut lines = Vec::new();
    for (unit, label) in unit_labels(&names, tree) {
        let figures = current.units.get(&Some(unit)).copied().unwrap_or_default();
        let people = units.people.get(&unit).copied().unwrap_or(0);
        lines.push((Some(label), (Some(unit), people, figures)));
    }
    if let Some(figures) = current.units.get(&None).filter(|f| f.requests > 0) {
        lines.push((None, (None, units.others, *figures)));
    }
    Ok(ordered_units(lines)
        .into_iter()
        .map(|(name, (id, people, figures))| ValueUnit {
            id,
            name,
            people,
            requests: figures.requests,
            minutes_saved: figures.minutes_saved,
        })
        .collect())
}
