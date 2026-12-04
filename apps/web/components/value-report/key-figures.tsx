import type { ReactNode } from 'react';
import { Card } from '@/components/ui';
import type { ValueFigures, ValueReport } from '@/lib/api';
import { formatCost, formatDay, formatEuros, formatHours, formatNumber } from '@/lib/format';

/** Whether any request of the period has an estimate. */
export function estimated(figures: ValueFigures): boolean {
  return figures.estimatedByAnswer + figures.estimatedBySkill > 0;
}

/**
 * The four figures at the top of the « Bilan » (ADR-246): the requests
 * handled, the hours they are estimated to have saved (and their value in
 * euros at the company's hourly cost), what the model cost, and that cost
 * for each hour saved; each beside the period before it. A figure the
 * platform cannot tell is said so, never shown as zero.
 */
export function KeyFigures({ report }: { report: ValueReport }) {
  const { current, previous } = report;
  return (
    <section aria-labelledby="value-key-figures" className="flex flex-col gap-2">
      <h2 id="value-key-figures" className="sr-only">
        Chiffres clés
      </h2>
      <p className="text-sm text-muted">
        Du {formatDay(report.firstDay)} au {formatDay(report.lastDay)}, comparé à la période du{' '}
        {formatDay(report.previousFirstDay)} au {formatDay(report.previousLastDay)}.
      </p>
      <ul className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <Figure
          label="Demandes traitées"
          value={formatNumber(current.requests)}
          before={formatNumber(previous.requests)}
          change={change(current.requests, previous.requests)}
        />
        <Figure
          label="Heures gagnées (estimation)"
          value={estimated(current) ? formatHours(current.minutesSaved) : 'Aucune estimation'}
          before={estimated(previous) ? formatHours(previous.minutesSaved) : 'aucune estimation'}
          change={
            estimated(current) && estimated(previous)
              ? change(current.minutesSaved, previous.minutesSaved)
              : null
          }
        >
          {current.valueEuros !== null && estimated(current) && (
            <p className="text-sm">
              soit environ {formatEuros(current.valueEuros)}, à{' '}
              {formatEuros(report.hourlyCostEuros ?? 0)} de l’heure
            </p>
          )}
        </Figure>
        <Figure
          label="Coût de l’IA"
          value={formatCost(current.costMicros)}
          before={formatCost(previous.costMicros)}
          change={change(current.costMicros, previous.costMicros)}
        />
        <Figure
          label="Coût de l’IA par heure gagnée"
          value={
            current.costPerHourMicros === null
              ? 'Aucune heure estimée'
              : formatCost(current.costPerHourMicros)
          }
          before={
            previous.costPerHourMicros === null
              ? 'aucune heure estimée'
              : formatCost(previous.costPerHourMicros)
          }
          change={null}
        />
      </ul>
    </section>
  );
}

function Figure({
  label,
  value,
  before,
  change,
  children,
}: {
  label: string;
  value: string;
  before: string;
  change: string | null;
  children?: ReactNode;
}) {
  return (
    <li>
      <Card className="flex h-full flex-col gap-1 p-4">
        <p className="text-sm text-muted">{label}</p>
        <p className="text-2xl font-semibold tracking-tight">{value}</p>
        {children}
        <p className="mt-auto pt-1 text-xs text-muted">
          Période précédente : {before}
          {change && ` (${change})`}
        </p>
      </Card>
    </li>
  );
}

/** The change from `before` to `now`, in whole percent; none from nothing. */
function change(now: number, before: number): string | null {
  if (before === 0) return null;
  const percent = Math.round(((now - before) / before) * 100);
  const sign = percent > 0 ? '+' : percent < 0 ? '−' : '';
  return `${sign}${formatNumber(Math.abs(percent))} %`;
}
