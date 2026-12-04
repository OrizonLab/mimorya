//! The monthly report of the « Bilan » (ADR-247), in French and plain
//! text: the four figures of the month just ended (requests handled, hours
//! saved by estimate and their value at the company's hourly cost, the AI's
//! cost to the company, that cost per hour saved), each beside the month
//! before, how the hours are estimated, and the link to « Bilan ». Nothing
//! of a conversation, nor of a person.

use chrono::NaiveDate;
use mimorya_core::model_supply::format_usd;
use mimorya_core::value_report::{month_before, month_name};

use crate::contract::ValueFigures;
use crate::mail::Mail;

pub struct MonthlyReportMail<'a> {
    pub product: &'a str,
    pub company: &'a str,
    pub reader: &'a str,
    pub email: &'a str,
    /// The month reported, by its first day.
    pub month: NaiveDate,
    pub current: &'a ValueFigures,
    /// The month before it.
    pub previous: &'a ValueFigures,
    /// « Bilan ».
    pub link: &'a str,
}

pub fn monthly_report_mail(report: &MonthlyReportMail<'_>) -> Mail {
    let MonthlyReportMail {
        product,
        company,
        reader,
        email,
        month,
        current,
        previous,
        link,
    } = report;
    let this = month_name(*month);
    let before = month_before(*month).map_or_else(|| "le mois d’avant".into(), month_name);
    let line =
        |label: &str, now: String, then: String| format!("{label} : {now} ({before} : {then})");
    let figures = [
        line(
            "Demandes traitées",
            grouped(current.requests),
            grouped(previous.requests),
        ),
        line(
            "Heures gagnées, estimation",
            hours_worth(current),
            hours_worth(previous),
        ),
        line(
            "Coût de l’IA",
            dollars(current.cost_micros),
            dollars(previous.cost_micros),
        ),
        line(
            "Coût de l’IA par heure gagnée",
            per_hour(current),
            per_hour(previous),
        ),
    ]
    .join("\n");
    Mail {
        to: email.to_string(),
        to_name: reader.to_string(),
        subject: format!("Bilan de {this} : {company}"),
        text: format!(
            "Bonjour {reader},\n\n\
             Voici ce que {product} a apporté à {company} en {this}, comparé à {before}.\n\n\
             {figures}\n\n\
             Les heures gagnées sont une estimation : pour chaque demande menée à bien, le temps \
             que la personne a dit avoir gagné, sinon le temps prévu pour la compétence \
             utilisée, sinon rien. Le coût de l’IA est celui que paie l’entreprise ; sur sa \
             propre clé, une estimation aux prix publics des modèles, un modèle non tarifé \
             comptant pour 0. La méthode, l’évolution et la répartition par unité sont dans \
             « Bilan » :\n\
             {link}\n\n\
             Vous recevez ce rapport parce que vous l’avez demandé. Pour ne plus le recevoir, \
             décochez « Le rapport mensuel du bilan » dans « Mon compte », section « E-mails \
             reçus ».\n"
        ),
    }
}

/// The hours saved, and their value in euros when the company set its
/// hourly cost; when no request was estimated, as on the screen, that none
/// was rather than zero (ADR-246).
fn hours_worth(figures: &ValueFigures) -> String {
    if figures.estimated_by_answer + figures.estimated_by_skill == 0 {
        return "aucune estimation".into();
    }
    let hours = hours(figures.minutes_saved);
    match figures.value_euros {
        Some(euros) => format!("{hours}, soit {}\u{a0}€", grouped(euros)),
        None => hours,
    }
}

/// The cost per hour saved, or why there is none.
fn per_hour(figures: &ValueFigures) -> String {
    figures
        .cost_per_hour_micros
        .map_or_else(|| "aucune heure estimée".into(), dollars)
}

/// Dollars to the thousandth, as the screen writes them.
fn dollars(micros: i64) -> String {
    let thousandths = (micros + micros.signum() * 500) / 1_000;
    format_usd(thousandths * 1_000)
}

/// Minutes as hours to the tenth, as the screen writes them: « 32,5 h ».
fn hours(minutes: i64) -> String {
    let tenths = (minutes.max(0) * 10 + 30) / 60;
    let (whole, tenth) = (tenths / 10, tenths % 10);
    if tenth == 0 {
        format!("{}\u{a0}h", grouped(whole))
    } else {
        format!("{},{tenth}\u{a0}h", grouped(whole))
    }
}

/// A whole number in thousands parted by a narrow space.
fn grouped(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A month whose requests were all estimated.
    fn figures(requests: i64, minutes: i64, euros: Option<i64>, cost: i64) -> ValueFigures {
        ValueFigures {
            requests,
            minutes_saved: minutes,
            value_euros: euros,
            cost_micros: cost,
            cost_per_hour_micros: (minutes > 0).then(|| cost * 60 / minutes),
            estimated_by_answer: requests,
            estimated_by_skill: 0,
            answerable: 0,
            answered: 0,
            actions_approved: 0,
            actions_refused: 0,
        }
    }

    fn mail(current: &ValueFigures, previous: &ValueFigures) -> Mail {
        monthly_report_mail(&MonthlyReportMail {
            product: "Mimorya",
            company: "Néo Maintenance",
            reader: "Claire Martin",
            email: "claire@example.test",
            month: "2026-11-01".parse().unwrap(),
            current,
            previous,
            link: "https://app.example.test/value",
        })
    }

    #[test]
    fn the_report_tells_the_four_figures_beside_the_month_before() {
        let sent = mail(
            &figures(1234, 1950, Some(1463), 45_200_000),
            &figures(95, 1200, Some(900), 38_000_000),
        );
        assert_eq!(sent.subject, "Bilan de novembre 2026 : Néo Maintenance");
        assert_eq!(sent.to, "claire@example.test");
        for line in [
            "en novembre 2026, comparé à octobre 2026.",
            "Demandes traitées : 1\u{202f}234 (octobre 2026 : 95)",
            "Heures gagnées, estimation : 32,5\u{a0}h, soit 1\u{202f}463\u{a0}€ \
             (octobre 2026 : 20\u{a0}h, soit 900\u{a0}€)",
            "Coût de l’IA : 45,20 USD (octobre 2026 : 38,00 USD)",
            "Coût de l’IA par heure gagnée : 1,391 USD (octobre 2026 : 1,90 USD)",
            "https://app.example.test/value",
            "Les heures gagnées sont une estimation",
        ] {
            assert!(sent.text.contains(line), "{line}\n{}", sent.text);
        }
    }

    #[test]
    fn without_an_estimate_it_says_so_and_invents_nothing() {
        // Requests none was estimated for, a month without any, and the
        // hourly cost set: neither hours nor euros.
        let unestimated = ValueFigures {
            estimated_by_answer: 0,
            ..figures(3, 0, Some(0), 1_500_000)
        };
        let sent = mail(&unestimated, &figures(0, 0, Some(0), 0));
        for line in [
            "Heures gagnées, estimation : aucune estimation (octobre 2026 : aucune estimation)",
            "Coût de l’IA par heure gagnée : aucune heure estimée \
             (octobre 2026 : aucune heure estimée)",
        ] {
            assert!(sent.text.contains(line), "{line}\n{}", sent.text);
        }
        assert!(!sent.text.contains('€'), "{}", sent.text);
    }

    #[test]
    fn a_time_said_saved_of_none_is_an_estimate_of_zero() {
        // « Non » answered: zero hours, worth nothing; without an hourly
        // cost, hours alone.
        let said_none = mail(&figures(2, 0, Some(0), 0), &figures(1, 30, None, 0));
        let line =
            "Heures gagnées, estimation : 0\u{a0}h, soit 0\u{a0}€ (octobre 2026 : 0,5\u{a0}h)";
        assert!(said_none.text.contains(line), "{}", said_none.text);
    }

    #[test]
    fn hours_are_written_to_the_tenth() {
        assert_eq!(hours(20), "0,3\u{a0}h");
        assert_eq!(hours(60), "1\u{a0}h");
        assert_eq!(hours(74_070), "1\u{202f}234,5\u{a0}h");
    }
}
