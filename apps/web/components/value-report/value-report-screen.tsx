'use client';

import { Download } from 'lucide-react';
import { useState } from 'react';
import { Button, Loaded } from '@/components/ui';
import { useApiData, type ReportPeriodView, type ValueReport } from '@/lib/api';
import { saveFile } from '@/lib/save-file';
import { EstimateMethod } from './estimate-method';
import { Evolution } from './evolution';
import { KeyFigures } from './key-figures';
import { PeriodPicker } from './period-picker';
import { reportCsv, reportFileName } from './report-csv';
import { Shares } from './shares';
import { SkillTable } from './skill-table';
import { UnitTable } from './unit-table';

/**
 * The « Bilan » (ADR-246): the company's, by unit, or one's own in « Mon
 * compte » (`own`), over the period chosen, compared with the one before
 * it; its figures downloaded as a CSV file. Without a request over the
 * period, it says so rather than show figures of nothing.
 */
export function ValueReportScreen({ own }: { own: boolean }) {
  const [period, setPeriod] = useState<ReportPeriodView>('current_month');
  const path = own ? '/account/value-report' : '/value-report';
  const state = useApiData<ValueReport>(`${path}?period=${period}`);
  return (
    <div className="flex flex-col gap-6">
      <PeriodPicker value={period} onChange={setPeriod} />
      <Loaded state={state}>{(report) => <Report report={report} own={own} />}</Loaded>
    </div>
  );
}

function Report({ report, own }: { report: ValueReport; own: boolean }) {
  function download() {
    const blob = new Blob([reportCsv(report)], { type: 'text/csv;charset=utf-8' });
    saveFile({ name: reportFileName(report, own), blob });
  }

  return (
    <div className="flex flex-col gap-6">
      <KeyFigures report={report} />
      {report.current.requests === 0 && (
        <p className="text-sm" role="status">
          {own
            ? 'Aucune de vos demandes ne s’est terminée sur cette période : il n’y a encore rien à mesurer.'
            : 'Aucune demande ne s’est terminée sur cette période : il n’y a encore rien à mesurer.'}
        </p>
      )}
      <EstimateMethod report={report} own={own} />
      <Evolution report={report} />
      {report.units && <UnitTable units={report.units} minPeople={report.minUnitPeople} />}
      <SkillTable skills={report.skills} minPeople={own ? null : report.minUnitPeople} />
      <Shares figures={report.current} />
      <div>
        <Button type="button" variant="secondary" onClick={download}>
          <Download className="size-4" aria-hidden />
          Télécharger en CSV
        </Button>
      </div>
    </div>
  );
}
