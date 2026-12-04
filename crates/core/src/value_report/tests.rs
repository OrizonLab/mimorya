use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use super::*;
use crate::authz::{OrgTree, OrgUnit, OrgUnitType};
use crate::time_saved::RequestOutcome;

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn tally(completed: bool, refused: i32, feedback: Option<i32>, skill: Option<i32>) -> OutcomeTally {
    OutcomeTally {
        outcome: RequestOutcome {
            completed,
            actions_refused: refused,
            feedback_minutes: feedback,
            skill_minutes: skill,
        },
        requests: 1,
        actions_approved: 0,
        actions_refused: i64::from(refused),
    }
}

#[test]
fn the_month_under_way_is_compared_with_as_long_a_stretch_of_the_one_before() {
    // 4 December, 11:00 in Paris.
    let now = at("2026-12-04T10:00:00Z");
    let spans = spans(ReportPeriod::CurrentMonth, now);
    assert_eq!(spans.current.start, at("2026-11-30T23:00:00Z"));
    assert_eq!(spans.current.end, now);
    assert_eq!(
        (spans.current.first_day, spans.current.last_day),
        (day("2026-12-01"), day("2026-12-04"))
    );
    assert_eq!(spans.previous.start, at("2026-10-31T23:00:00Z"));
    assert_eq!(spans.previous.end, at("2026-11-04T10:00:00Z"));
    assert_eq!(
        (spans.previous.first_day, spans.previous.last_day),
        (day("2026-11-01"), day("2026-11-04"))
    );

    // The 31st compared with the end of a shorter month, at the same time
    // in Paris: noon in summer time, noon in winter time.
    let spans = spans_at(ReportPeriod::CurrentMonth, "2027-03-31T10:00:00Z");
    assert_eq!(spans.previous.end, at("2027-02-28T11:00:00Z"));
    assert_eq!(spans.previous.last_day, day("2027-02-28"));
}

fn spans_at(period: ReportPeriod, now: &str) -> Spans {
    spans(period, at(now))
}

#[test]
fn the_previous_month_is_whole_and_compared_with_the_one_before() {
    let spans = spans_at(ReportPeriod::PreviousMonth, "2026-12-04T10:00:00Z");
    assert_eq!(spans.current.start, at("2026-10-31T23:00:00Z"));
    assert_eq!(spans.current.end, at("2026-11-30T23:00:00Z"));
    assert_eq!(
        (spans.current.first_day, spans.current.last_day),
        (day("2026-11-01"), day("2026-11-30"))
    );
    // October began in summer time.
    assert_eq!(spans.previous.start, at("2026-09-30T22:00:00Z"));
    assert_eq!(spans.previous.end, spans.current.start);
    assert_eq!(spans.previous.last_day, day("2026-10-31"));
}

#[test]
fn three_and_twelve_months_include_the_month_under_way() {
    let spans = spans_at(ReportPeriod::Quarter, "2026-12-04T10:00:00Z");
    assert_eq!(spans.current.first_day, day("2026-10-01"));
    assert_eq!(spans.current.last_day, day("2026-12-04"));
    assert_eq!(
        (spans.previous.first_day, spans.previous.last_day),
        (day("2026-07-01"), day("2026-09-04"))
    );

    let spans = spans_at(ReportPeriod::TwelveMonths, "2026-12-04T10:00:00Z");
    assert_eq!(spans.current.first_day, day("2026-01-01"));
    assert_eq!(
        (spans.previous.first_day, spans.previous.last_day),
        (day("2025-01-01"), day("2025-12-04"))
    );
    // Twenty-four months back at most: the ledger keeps twenty-five.
    let spans = spans_at(ReportPeriod::TwelveMonths, "2026-12-31T22:00:00Z");
    assert_eq!(spans.previous.first_day, day("2025-01-01"));
}

#[test]
fn a_period_s_evolution_is_told_by_day_week_or_month() {
    let periods: Vec<_> = ReportPeriod::ALL
        .iter()
        .map(|p| (p.key(), p.granularity().key()))
        .collect();
    assert_eq!(
        periods,
        [
            ("current_month", "day"),
            ("previous_month", "day"),
            ("quarter", "week"),
            ("twelve_months", "month"),
        ]
    );
    // A week starts on Monday, never before the period.
    let weeks = Granularity::Week.points(day("2026-10-01"), day("2026-10-20"));
    assert_eq!(
        weeks,
        [
            day("2026-10-01"),
            day("2026-10-05"),
            day("2026-10-12"),
            day("2026-10-19")
        ]
    );
    let months = Granularity::Month.points(day("2026-01-01"), day("2026-03-04"));
    assert_eq!(
        months,
        [day("2026-01-01"), day("2026-02-01"), day("2026-03-01")]
    );
    assert_eq!(
        Granularity::Day
            .points(day("2026-12-01"), day("2026-12-03"))
            .len(),
        3
    );
}

#[test]
fn a_request_counts_the_answer_then_the_skill_then_nothing() {
    let mut figures = Figures::default();
    for line in [
        tally(true, 0, Some(30), Some(15)),
        tally(true, 0, Some(0), Some(15)),
        tally(true, 0, None, Some(15)),
        tally(true, 0, None, None),
        // Failed or refused: handled or not, they save nothing.
        tally(false, 0, None, Some(15)),
        tally(true, 1, None, Some(15)),
    ] {
        figures.add(&line);
    }
    assert_eq!(figures.requests, 5);
    assert_eq!(figures.minutes_saved, 45);
    assert_eq!(
        (figures.estimated_by_answer, figures.estimated_by_skill),
        (2, 1)
    );
    assert_eq!((figures.answerable, figures.answered), (4, 2));
    assert_eq!(figures.actions_refused, 1);
}

#[test]
fn hours_turn_into_euros_and_the_cost_into_a_cost_an_hour() {
    let figures = Figures {
        minutes_saved: 90,
        cost_micros: 3_000_000,
        ..Figures::default()
    };
    assert_eq!(figures.value_euros(Some(45)), Some(68));
    assert_eq!(figures.value_euros(None), None);
    assert_eq!(figures.cost_per_hour_micros(), Some(2_000_000));
    assert_eq!(Figures::default().cost_per_hour_micros(), None);
}

#[test]
fn a_unit_of_fewer_than_five_people_is_told_with_the_others() {
    let (big, small, gone) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let shown = shown_units(&[(big, MIN_UNIT_PEOPLE), (small, MIN_UNIT_PEOPLE - 1)]);
    assert_eq!(shown, [big]);

    let span = spans_at(ReportPeriod::CurrentMonth, "2026-12-04T10:00:00Z").current;
    let skill = Uuid::new_v4();
    let line = |unit, skill, day_text: &str| DayTally {
        day: day(day_text),
        unit,
        skill,
        tally: tally(true, 0, None, Some(20)),
    };
    let tallies = [
        line(Some(big), Some(skill), "2026-12-01"),
        line(Some(small), Some(skill), "2026-12-01"),
        line(Some(gone), None, "2026-12-03"),
        line(None, None, "2026-12-04"),
    ];
    let costs = [(day("2026-12-02"), 500), (day("2026-12-04"), 250)];
    let drawn = draw(&span, Granularity::Day, &tallies, &costs, &shown);

    assert_eq!(drawn.totals.requests, 4);
    assert_eq!(drawn.totals.cost_micros, 750);
    assert_eq!(drawn.units.len(), 2);
    assert_eq!(drawn.units[&Some(big)].requests, 1);
    assert_eq!(drawn.units[&None].requests, 3);
    assert_eq!(drawn.skills[&skill].minutes_saved, 40);
    // Every day of the period, even without a request.
    let series: Vec<_> = drawn
        .series
        .iter()
        .map(|p| (p.start, p.figures.requests, p.figures.cost_micros))
        .collect();
    assert_eq!(
        series,
        [
            (day("2026-12-01"), 2, 0),
            (day("2026-12-02"), 0, 500),
            (day("2026-12-03"), 1, 0),
            (day("2026-12-04"), 1, 250),
        ]
    );
}

#[test]
fn a_remainder_of_one_to_four_people_takes_the_smallest_unit_with_it() {
    assert!(!too_few(0));
    assert!(too_few(1));
    assert!(too_few(MIN_UNIT_PEOPLE - 1));
    assert!(!too_few(MIN_UNIT_PEOPLE));

    let (large, small, equal) = (Uuid::from_u128(3), Uuid::from_u128(2), Uuid::from_u128(1));
    let people = [(large, 9), (small, 5), (equal, 5)];
    let mut shown = shown_units(&people);
    assert_eq!(shown.len(), 3);
    // The fewest people first, the first identifier among equals.
    assert!(fold_smallest(&mut shown, &people));
    assert_eq!(shown, [large, small]);
    assert!(fold_smallest(&mut shown, &people));
    assert_eq!(shown, [large]);
    assert!(fold_smallest(&mut shown, &people));
    assert!(shown.is_empty());
    assert!(!fold_smallest(&mut shown, &people));
}

#[test]
fn a_skill_fewer_than_five_people_used_is_not_listed() {
    let (shared, own) = (Uuid::new_v4(), Uuid::new_v4());
    let people = [(shared, MIN_UNIT_PEOPLE), (own, 1)];
    assert_eq!(shown_skills(&people), [shared]);
    assert!(shown_skills(&[(own, MIN_UNIT_PEOPLE - 1)]).is_empty());
}

#[test]
fn two_units_of_the_same_name_are_told_by_their_path() {
    let unit = |name: &str, parent| OrgUnit {
        id: Uuid::new_v4(),
        parent_id: parent,
        name: name.to_string(),
        unit_type: OrgUnitType::Team,
        lead_user_id: None,
    };
    let company = unit("Néo", None);
    let (lyon, lille) = (
        unit("Lyon", Some(company.id)),
        unit("Lille", Some(company.id)),
    );
    let (first, second) = (
        unit("Atelier", Some(lyon.id)),
        unit("Atelier", Some(lille.id)),
    );
    let support = unit("Support", Some(company.id));
    let gone = Uuid::new_v4();
    let names = [
        (first.id, "Atelier".to_string()),
        (second.id, "Atelier".to_string()),
        (support.id, "Support".to_string()),
        (gone, "Support".to_string()),
    ];
    let ids = (first.id, second.id, support.id);
    let tree = OrgTree::new(vec![company, lyon, lille, first, second, support]).unwrap();
    assert_eq!(
        unit_labels(&names, &tree),
        [
            (ids.0, "Néo › Lyon › Atelier".to_string()),
            (ids.1, "Néo › Lille › Atelier".to_string()),
            (ids.2, "Néo › Support".to_string()),
            // Removed since: its name.
            (gone, "Support".to_string()),
        ]
    );
    // Its namesake told with the others: still by its path.
    assert_eq!(
        unit_labels(&[(ids.0, "Atelier".to_string())], &tree),
        [(ids.0, "Néo › Lyon › Atelier".to_string())]
    );
}

#[test]
fn skills_are_the_most_used_first_and_units_listed_by_name() {
    let used = |requests, minutes_saved| Figures {
        requests,
        minutes_saved,
        ..Figures::default()
    };
    let mut skills = vec![
        ("devis".to_string(), used(3, 30)),
        ("relance".to_string(), used(5, 10)),
        ("planning".to_string(), used(3, 60)),
    ];
    for extra in 0..12 {
        skills.push((format!("rare-{extra:02}"), used(1, 0)));
    }
    let top = top_skills(skills);
    assert_eq!(top.len(), TOP_SKILLS);
    let names: Vec<&str> = top.iter().take(4).map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["relance", "planning", "devis", "rare-00"]);

    let units = ordered_units(vec![
        (None, 1),
        (Some("Support".to_string()), 2),
        (Some("atelier".to_string()), 3),
    ]);
    let names: Vec<Option<&str>> = units.iter().map(|(n, _)| n.as_deref()).collect();
    assert_eq!(names, [Some("atelier"), Some("Support"), None]);
}
