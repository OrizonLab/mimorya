import type { ValueFigures, ValueReport } from '@/lib/api';
import { csvText } from '@/lib/csv';
import { OTHERS } from './unit-table';

const COLUMNS = ['Rubrique', 'Élément', 'Mesure', 'Valeur'];

/** A number as a French spreadsheet reads it: « 2,5 ». */
function number(value: number, digits = 0): string {
  return value.toLocaleString('fr-FR', { useGrouping: false, maximumFractionDigits: digits });
}

const hours = (minutes: number) => number(minutes / 60, 2);
const dollars = (micros: number) => number(micros / 1_000_000, 6);

/**
 * The « Bilan » as a CSV file (ADR-246): its aggregates only, one measure a
 * row (the period and the one before it, each point of the evolution,
 * each unit, each skill), never a person's.
 */
export function reportCsv(report: ValueReport): string {
  const rows: string[][] = [COLUMNS];
  const span = (first: string, last: string) => `du ${first} au ${last}`;
  rows.push(...figureRows('Période', span(report.firstDay, report.lastDay), report.current));
  rows.push(
    ...figureRows(
      'Période précédente',
      span(report.previousFirstDay, report.previousLastDay),
      report.previous,
    ),
  );
  if (report.hourlyCostEuros !== null) {
    rows.push([
      'Réglage',
      'Entreprise',
      'Coût horaire moyen (euros)',
      number(report.hourlyCostEuros),
    ]);
  }
  for (const point of report.series) {
    rows.push(['Évolution', point.start, 'Demandes traitées', number(point.requests)]);
    rows.push(['Évolution', point.start, 'Heures gagnées (estimation)', hours(point.minutesSaved)]);
    rows.push(['Évolution', point.start, 'Coût de l’IA (dollars)', dollars(point.costMicros)]);
  }
  for (const unit of report.units ?? []) {
    const name = unit.name ?? OTHERS;
    rows.push(['Unité', name, 'Personnes actives', number(unit.people)]);
    rows.push(['Unité', name, 'Demandes traitées', number(unit.requests)]);
    rows.push(['Unité', name, 'Heures gagnées (estimation)', hours(unit.minutesSaved)]);
  }
  for (const skill of report.skills) {
    rows.push(['Compétence', skill.name, 'Demandes traitées', number(skill.requests)]);
    rows.push(['Compétence', skill.name, 'Heures gagnées (estimation)', hours(skill.minutesSaved)]);
  }
  return csvText(rows);
}

function figureRows(part: string, span: string, figures: ValueFigures): string[][] {
  const rows: [string, string][] = [
    ['Demandes traitées', number(figures.requests)],
    ['Heures gagnées (estimation)', hours(figures.minutesSaved)],
    ['Coût de l’IA (dollars)', dollars(figures.costMicros)],
    ['Demandes estimées d’après la réponse de la personne', number(figures.estimatedByAnswer)],
    ['Demandes estimées d’après le temps de leur compétence', number(figures.estimatedBySkill)],
    ['Demandes pouvant recevoir un avis', number(figures.answerable)],
    ['Demandes avec un avis', number(figures.answered)],
    ['Actions validées', number(figures.actionsApproved)],
    ['Actions refusées', number(figures.actionsRefused)],
  ];
  if (figures.valueEuros !== null)
    rows.push(['Valeur estimée (euros)', number(figures.valueEuros)]);
  if (figures.costPerHourMicros !== null) {
    rows.push(['Coût de l’IA par heure gagnée (dollars)', dollars(figures.costPerHourMicros)]);
  }
  return rows.map(([measure, value]) => [part, span, measure, value]);
}

/** The file's name, after whose « Bilan » it is and its days. */
export function reportFileName(report: ValueReport, own: boolean): string {
  return `${own ? 'mon-bilan' : 'bilan'}-${report.firstDay}-au-${report.lastDay}.csv`;
}
