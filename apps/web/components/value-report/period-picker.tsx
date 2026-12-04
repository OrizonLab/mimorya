'use client';

import { Radio } from '@/components/ui';
import type { ReportPeriodView } from '@/lib/api';

export const PERIODS: { value: ReportPeriodView; label: string }[] = [
  { value: 'current_month', label: 'Mois en cours' },
  { value: 'previous_month', label: 'Mois précédent' },
  { value: 'quarter', label: 'Trois derniers mois' },
  { value: 'twelve_months', label: 'Douze derniers mois' },
];

/** The period the « Bilan » tells (ADR-246): a group of radios, reached and
 * changed with the keyboard. */
export function PeriodPicker({
  value,
  onChange,
}: {
  value: ReportPeriodView;
  onChange: (period: ReportPeriodView) => void;
}) {
  return (
    <fieldset className="flex flex-wrap gap-x-4 gap-y-2">
      <legend className="mb-2 text-sm font-medium">Période</legend>
      {PERIODS.map((period) => (
        <label key={period.value} className="flex items-center gap-2 text-sm">
          <Radio
            name="value-report-period"
            value={period.value}
            checked={value === period.value}
            onChange={() => onChange(period.value)}
          />
          {period.label}
        </label>
      ))}
    </fieldset>
  );
}
