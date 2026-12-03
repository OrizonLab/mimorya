'use client';

import { useEffect, useState } from 'react';
import type { AdminSectionKey } from '@/lib/admin-sections';
import { api, useAction, type GettingStarted, type InterfaceChange, type Me } from '@/lib/api';
import { useSyncedState } from '@/lib/use-synced-state';
import { STEP_PERMISSIONS } from './steps';

/**
 * The « Mise en route » of the administration (ADR-237): its steps, read
 * when the page opens and again whenever the tab shown changes while the
 * panel is shown, and the reader's choice to hide it or show it again,
 * kept by the API. `steps` is null until read, when the reader takes none
 * of them, or when the reading fails: the panel is then left out.
 */
export function useGettingStarted(me: Me, section: AdminSectionKey | undefined) {
  const takes = STEP_PERMISSIONS.some((p) => me.permissions.includes(p));
  // Taken again when the profile, read anew at each navigation, says otherwise.
  const [hidden, setHidden] = useSyncedState(me.gettingStartedHidden);
  const [steps, setSteps] = useState<GettingStarted | null>(null);
  const action = useAction();
  // Hidden, it is read once: whether the reader may show it again.
  const reading = hidden ? null : section;

  useEffect(() => {
    if (!takes) return;
    let current = true;
    api
      .get<GettingStarted>('/admin/getting-started')
      .then((read) => current && setSteps(read))
      .catch(() => current && setSteps(null));
    return () => {
      current = false;
    };
  }, [takes, reading]);

  async function choose(next: boolean) {
    const saved = await action.run(() =>
      api.put('/account/interface', {
        gettingStartedHidden: next,
      } satisfies InterfaceChange),
    );
    if (saved) setHidden(next);
  }

  return {
    steps: takes ? steps : null,
    hidden,
    hide: () => void choose(true),
    show: () => void choose(false),
    pending: action.pending,
    error: action.error,
  };
}
