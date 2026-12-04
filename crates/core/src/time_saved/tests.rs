use super::*;
use crate::ErrorCode;

fn outcome(
    completed: bool,
    refused: i32,
    feedback: Option<i32>,
    skill: Option<i32>,
) -> RequestOutcome {
    RequestOutcome {
        completed,
        actions_refused: refused,
        feedback_minutes: feedback,
        skill_minutes: skill,
    }
}

#[test]
fn the_person_s_answer_comes_first_then_the_skill_then_nothing() {
    let answered = outcome(true, 0, Some(15), Some(30)).estimate();
    assert_eq!(
        (answered.minutes, answered.source),
        (15, EstimateSource::Answer)
    );
    // « Non » is an answer: the skill's time does not replace it.
    let no = outcome(true, 0, Some(0), Some(30)).estimate();
    assert_eq!((no.minutes, no.source), (0, EstimateSource::Answer));
    let skill = outcome(true, 0, None, Some(30)).estimate();
    assert_eq!((skill.minutes, skill.source), (30, EstimateSource::Skill));
    let nothing = outcome(true, 0, None, None).estimate();
    assert_eq!(
        (nothing.minutes, nothing.source),
        (0, EstimateSource::Nothing)
    );
}

#[test]
fn a_request_failed_stopped_or_refused_counts_no_time() {
    for counted_out in [
        outcome(false, 0, None, Some(30)),
        outcome(true, 1, Some(60), Some(30)),
    ] {
        let estimate = counted_out.estimate();
        assert_eq!(
            (estimate.minutes, estimate.source),
            (0, EstimateSource::NotCounted)
        );
    }
    assert!(!outcome(false, 0, None, None).handled());
    // Handled, an action refused all the same: counted, without its time.
    assert!(outcome(true, 1, None, None).handled());
}

#[test]
fn five_answers_each_their_minutes() {
    let minutes: Vec<i32> = TimeSavedAnswer::ALL.iter().map(|a| a.minutes()).collect();
    assert_eq!(minutes, [0, 5, 15, 30, 60]);
    for answer in TimeSavedAnswer::ALL {
        assert_eq!(TimeSavedAnswer::checked(answer.minutes()), Ok(answer));
    }
    assert_eq!(TimeSavedAnswer::HourOrMore.label(), "1 h ou plus");
    for unknown in [-5, 1, 10, 45, 61, 120] {
        let refused = TimeSavedAnswer::checked(unknown).unwrap_err();
        assert_eq!(refused.code, ErrorCode::Validation);
    }
}

#[test]
fn a_skill_saves_a_minute_to_a_day_and_an_hour_costs_one_to_a_thousand_euros() {
    assert_eq!(checked_skill_minutes(1), Ok(1));
    assert_eq!(checked_skill_minutes(480), Ok(480));
    for refused in [0, -1, 481] {
        assert!(checked_skill_minutes(refused).is_err());
    }
    assert_eq!(checked_hourly_cost(45), Ok(45));
    for refused in [0, 1001] {
        let error = checked_hourly_cost(refused).unwrap_err();
        assert_eq!(
            error.message,
            "Le coût horaire moyen compte de 1 à 1000 euros"
        );
    }
}

#[test]
fn a_stored_hourly_cost_counts_within_its_bounds_only() {
    assert_eq!(stored_hourly_cost(Some(45)), Some(45));
    for ignored in [None, Some(0), Some(1001), Some(i64::MAX)] {
        assert_eq!(stored_hourly_cost(ignored), None);
    }
}
