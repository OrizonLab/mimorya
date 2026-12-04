'use client';

import { useId, useState } from 'react';
import { Card, Cell, DataTable, Radio } from '@/components/ui';
import type { SeriesGranularityView, ValuePoint, ValueReport } from '@/lib/api';
import { formatCost, formatDay, formatHours, formatNumber } from '@/lib/format';

type Measure = 'minutesSaved' | 'requests' | 'costMicros';

const MEASURES: Record<Measure, { label: string; format: (n: number) => string }> = {
  minutesSaved: { label: 'Heures gagnées (estimation)', format: formatHours },
  requests: { label: 'Demandes traitées', format: formatNumber },
  costMicros: { label: 'Coût de l’IA', format: formatCost },
};

/** The measures, in the order they are offered. */
const ORDER: Measure[] = ['minutesSaved', 'requests', 'costMicros'];

const POINT_NAMES: Record<SeriesGranularityView, string> = {
  day: 'Jour',
  week: 'Semaine du',
  month: 'Mois du',
};

/**
 * The period's evolution (ADR-246): one measure at a time, chosen among
 * three, as bars on one axis, each point's value in its tooltip; the same
 * figures in a table beneath, for the keyboard, a screen reader and
 * anyone who prefers to read them.
 */
export function Evolution({ report }: { report: ValueReport }) {
  const [measure, setMeasure] = useState<Measure>('minutesSaved');
  const chosen = MEASURES[measure];
  const name = useId();
  const points = report.series;
  const top = Math.max(0, ...points.map((p) => p[measure]));
  const point = POINT_NAMES[report.granularity];
  const highest = points.find((p) => top > 0 && p[measure] === top);
  const first = points.at(0);
  const last = points.at(-1);
  const summary = highest
    ? `${chosen.label} : au plus ${chosen.format(top)}, ${point.toLowerCase()} ${formatDay(highest.start)}.`
    : `${chosen.label} : rien sur la période.`;

  return (
    <section aria-labelledby={`${name}-title`} className="flex flex-col gap-3">
      <h2 id={`${name}-title`} className="font-medium">
        Évolution
      </h2>
      <fieldset className="flex flex-wrap gap-x-4 gap-y-2">
        <legend className="sr-only">Mesure montrée</legend>
        {ORDER.map((m) => (
          <label key={m} className="flex items-center gap-2 text-sm">
            <Radio
              name={`${name}-measure`}
              value={m}
              checked={measure === m}
              onChange={() => setMeasure(m)}
            />
            {MEASURES[m].label}
          </label>
        ))}
      </fieldset>
      <Card className="p-4">
        <p className="mb-2 text-xs text-muted">
          {chosen.label} · au plus {chosen.format(top)}
        </p>
        <div
          role="img"
          aria-label={summary}
          className="flex h-40 items-end gap-0.5 border-b border-line"
        >
          {points.map((p) => (
            <Bar key={p.start} point={p} measure={measure} top={top} format={chosen.format} />
          ))}
        </div>
        {first && last && (
          <div aria-hidden className="mt-1 flex justify-between text-xs text-muted">
            <span>{formatDay(first.start)}</span>
            <span>{formatDay(last.start)}</span>
          </div>
        )}
      </Card>
      <details className="text-sm">
        <summary className="w-fit cursor-pointer rounded text-accent hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
          Voir le tableau de l’évolution
        </summary>
        <DataTable
          className="mt-2"
          columns={[point, 'Demandes traitées', 'Heures gagnées (estimation)', 'Coût de l’IA']}
        >
          {points.map((p) => (
            <tr key={p.start}>
              <Cell>{formatDay(p.start)}</Cell>
              <Cell>{formatNumber(p.requests)}</Cell>
              <Cell>{formatHours(p.minutesSaved)}</Cell>
              <Cell>{formatCost(p.costMicros)}</Cell>
            </tr>
          ))}
        </DataTable>
      </details>
    </section>
  );
}

/** One point's bar, from the baseline, its value in its tooltip. */
function Bar({
  point,
  measure,
  top,
  format,
}: {
  point: ValuePoint;
  measure: Measure;
  top: number;
  format: (n: number) => string;
}) {
  const value = point[measure];
  const height = top > 0 ? (value / top) * 100 : 0;
  return (
    <div
      className="flex h-full min-w-0 flex-1 items-end"
      title={`${formatDay(point.start)} : ${format(value)}`}
    >
      <div
        className="w-full rounded-t bg-accent forced-colors:bg-[CanvasText]"
        style={{ height: `${height}%` }}
      />
    </div>
  );
}
