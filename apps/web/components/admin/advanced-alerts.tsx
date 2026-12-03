'use client';

import { useEffect, useState } from 'react';
import { api, type PolicyProposals, type RetentionView } from '@/lib/api';
import { formatDate } from '@/lib/format';
import type { AdminSectionKey } from '@/lib/admin-sections';

/** What an advanced tab holds that should not wait (ADR-231). */
interface Alert {
  section: AdminSectionKey;
  label: string;
  text: string;
}

/**
 * The urgent points of the advanced tabs the person may open but the simple
 * view hides, each leading to its tab: an authorization another
 * administrator proposed, which expires if nobody decides it; a shortening
 * of the data's retention, which will delete data once it applies. A
 * reading that fails shows nothing: the tab says it when opened.
 */
export function AdvancedAlerts({
  hidden,
  onOpen,
}: {
  hidden: readonly { key: AdminSectionKey; label: string }[];
  onOpen: (section: AdminSectionKey) => void;
}) {
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const policies = hidden.find((s) => s.key === 'policies');
  const retention = hidden.find((s) => s.key === 'retention');

  useEffect(() => {
    let current = true;
    const found: Promise<Alert | null>[] = [];
    if (policies) {
      found.push(
        api
          .get<PolicyProposals>('/admin/policy-proposals')
          .then(({ proposals }) => {
            const waiting = proposals.filter((p) => p.status === 'pending' && !p.mine).length;
            if (waiting === 0) return null;
            return {
              section: policies.key,
              label: policies.label,
              // Proposed by others than the reader, by one or several.
              text:
                waiting === 1
                  ? 'Une autorisation proposée attend votre décision.'
                  : `${waiting} autorisations proposées attendent votre décision.`,
            };
          })
          .catch(() => null),
      );
    }
    if (retention) {
      found.push(
        api
          .get<RetentionView>('/admin/retention')
          .then(({ durations }) => {
            const next = durations
              .map((d) => d.shorteningAppliesAt)
              .filter((at): at is string => at !== undefined)
              .sort()[0];
            return next === undefined
              ? null
              : {
                  section: retention.key,
                  label: retention.label,
                  text: `Une durée raccourcie s’appliquera le ${formatDate(next)} : les données plus anciennes seront alors supprimées.`,
                };
          })
          .catch(() => null),
      );
    }
    void Promise.all(found).then((read) => {
      if (current) setAlerts(read.filter((a): a is Alert => a !== null));
    });
    return () => {
      current = false;
    };
  }, [policies, retention]);

  if (alerts.length === 0) return null;
  return (
    <section aria-label="Points à traiter" className="mb-4 flex flex-col gap-2">
      {alerts.map((alert) => (
        <div
          key={alert.section}
          className="flex flex-wrap items-center gap-3 rounded-lg border border-warn/40 bg-warn-soft px-3 py-2 text-sm"
        >
          <span className="flex-1">
            <span className="font-medium">{alert.label} :</span> {alert.text}
          </span>
          <button
            type="button"
            onClick={() => onOpen(alert.section)}
            className="rounded-md font-medium text-fg underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
          >
            Ouvrir « {alert.label} »
          </button>
        </div>
      ))}
    </section>
  );
}
