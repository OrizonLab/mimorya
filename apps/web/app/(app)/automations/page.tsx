'use client';

import { useRouter } from 'next/navigation';
import { useEffect } from 'react';
import { visibleAutomationTabs } from '@/components/automations';
import { Spinner } from '@/components/ui';
import { useMe } from '@/lib/me-context';

/**
 * « Automatisations » opens on the first tab its reader sees: « Tâches
 * planifiées » at the latest, before the triggers' ever.
 */
export default function AutomationsPage() {
  const me = useMe();
  const router = useRouter();
  const first =
    visibleAutomationTabs({ me, ownsTriggers: false })[0]?.href ?? '/automations/scheduled-tasks';
  useEffect(() => router.replace(first), [router, first]);
  return <Spinner />;
}
