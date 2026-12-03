'use client';

import { useEffect, useState } from 'react';
import type { AdminSectionKey } from '@/lib/admin-sections';
import {
  api,
  ApiError,
  loadFailure,
  useAction,
  type GettingStarted,
  type InterfaceChange,
  type Me,
} from '@/lib/api';
import { useSyncedState } from '@/lib/use-synced-state';
import { STEP_PERMISSIONS } from './steps';

/**
 * The « Mise en route » of the administration (ADR-237): its steps, read
 * when the page opens and again whenever the tab shown changes while the
 * panel is shown, and the reader's choice to hide it or show it again,
 * kept by the API. `steps` is null until read, or when the reader takes
 * none of them (a refusal): the panel is then left out, and nothing said.
 * Another failure is said in `readError`, what was read before kept; the
 * panel hidden, it may still be shown again, which reads it anew.
 */
export function useGettingStarted(me: Me, section: AdminSectionKey | undefined) {
  const takes = STEP_PERMISSIONS.some((p) => me.permissions.includes(p));
  // Taken again when the profile, read anew at each navigation, says otherwise.
  const [hidden, setHidden] = useSyncedState(me.gettingStartedHidden);
  const [steps, setSteps] = useState<GettingStarted | null>(null);
  const [readError, setReadError] = useState<string | null>(null);
  const action = useAction();
  // Hidden, it is read once: whether the reader may show it again.
  const reading = hidden ? null : section;

  useEffect(() => {
    if (!takes) return;
    let current = true;
    api
      .get<GettingStarted>('/admin/getting-started')
      .then((read) => {
        if (!current) return;
        setSteps(read);
        setReadError(null);
      })
      .catch((e: unknown) => {
        if (!current) return;
        if (e instanceof ApiError && e.status === 403) {
          setSteps(null);
          setReadError(null);
        } else {
          setReadError(loadFailure(e));
        }
      });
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
    readError: takes && !hidden ? readError : null,
    /** Hidden, whether « Afficher la mise en route » is offered. */
    showable: takes && (steps !== null || readError !== null),
    hidden,
    hide: () => void choose(true),
    show: () => void choose(false),
    pending: action.pending,
    error: action.error,
  };
}
