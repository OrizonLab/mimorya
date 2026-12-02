'use client';

import { useEffect, useState } from 'react';
import { api, type InboundHookList } from '@/lib/api';

/**
 * Whether one without the right to triggers still owns some (ADR-229):
 * their tab stays, so that they may pause or delete them. Asked only of
 * who lacks the right; a failure leaves the tab hidden, as before.
 */
export function useOwnsTriggers(mayTrigger: boolean): boolean {
  const [owns, setOwns] = useState(false);
  useEffect(() => {
    if (mayTrigger) return;
    let cancelled = false;
    api
      .get<InboundHookList>('/inbound-hooks')
      .then((list) => !cancelled && setOwns(list.hooks.length > 0))
      .catch(() => !cancelled && setOwns(false));
    return () => {
      cancelled = true;
    };
  }, [mayTrigger]);
  return owns;
}
