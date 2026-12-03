'use client';

import { Loaded } from '@/components/ui';
import { useApiData, type ApprovalRoutingView, type AutonomyView } from '@/lib/api';
import { ApprovalRoutingForm } from './approval-routing-form';
import { AutonomyForm } from './autonomy-form';

/**
 * The level the company's requests start at (ADR-240), and which actions a
 * manager validates, rather than whom the agent acts for (ADR-059).
 */
export function ApprovalRoutingTab() {
  const autonomy = useApiData<AutonomyView>('/admin/autonomy');
  const routing = useApiData<ApprovalRoutingView>('/admin/approval-routing');
  return (
    <div className="flex flex-col gap-4">
      <Loaded state={autonomy}>
        {(data) => <AutonomyForm data={data} onSaved={autonomy.reload} />}
      </Loaded>
      <Loaded state={routing}>
        {(data) => <ApprovalRoutingForm data={data} onSaved={routing.reload} />}
      </Loaded>
    </div>
  );
}
