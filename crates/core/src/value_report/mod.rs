//! The « Bilan » (ADR-246): what the platform brought a company, or a
//! person, over a period compared with the one before it, drawn from what
//! it recorded of each request when it ended (ADR-245) and what the model
//! cost, never from what was asked or answered. The company's figures are
//! told by unit, a unit of fewer than five people active over the period
//! told with the others, and by skill, a skill fewer than five people used
//! left out of the list; no line stands for one person but one's own. Its
//! monthly report leaves by e-mail on the first working day of each month
//! to who asked for it (ADR-247).

mod figures;
mod monthly;
mod period;
mod report;
mod series;
mod units;

pub use figures::{Figures, OutcomeTally};
pub use monthly::{MONTHLY_REPORT_HOUR, month_before, month_name, monthly_report_due};
pub use period::{ReportPeriod, Span, Spans, spans};
pub use report::{DayTally, Drawn, Point, TOP_SKILLS, draw, ordered_units, top_skills};
pub use series::Granularity;
pub use units::{MIN_UNIT_PEOPLE, fold_smallest, shown_skills, shown_units, too_few, unit_labels};

#[cfg(test)]
mod tests;
