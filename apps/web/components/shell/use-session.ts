'use client';

import { useRouter } from 'next/navigation';
import { useCallback, useEffect, useRef, useState } from 'react';
import { api, ApiError, loadFailure, type ApprovalList, type Me } from '@/lib/api';

const PENDING_REFRESH_MS = 20_000;

/**
 * Signed-in user; redirects to the login page when the session is missing.
 * Any other failure of the first reading (a timeout included) is given, with
 * a way to retry. Read again at each navigation, `pathname` changing: what
 * an administrator just changed (the company's model, a role) shows on the
 * next screen without a reload (ADR-227); a later reading that fails keeps
 * the profile shown, and one that says the same keeps it as it is.
 */
export function useCurrentUser(pathname: string): {
  me: Me | null;
  error: string | null;
  retry: () => void;
  logout: () => Promise<void>;
} {
  const router = useRouter();
  const [me, setMe] = useState<Me | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const loaded = useRef(false);

  useEffect(() => {
    // A reading overtaken by a later one, slower to answer, is dropped.
    let latest = true;
    const first = !loaded.current;
    if (first) setError(null);
    api
      .get<Me>('/auth/me')
      .then((read) => {
        if (!latest) return;
        loaded.current = true;
        setMe((shown) => (shown && JSON.stringify(shown) === JSON.stringify(read) ? shown : read));
      })
      .catch((failure: unknown) => {
        if (!latest) return;
        if (failure instanceof ApiError && failure.status === 401) router.replace('/login');
        else if (first) setError(loadFailure(failure));
      });
    return () => {
      latest = false;
    };
  }, [router, attempt, pathname]);

  const retry = useCallback(() => setAttempt((n) => n + 1), []);

  const logout = useCallback(async () => {
    await api.post('/auth/logout').catch(() => undefined);
    router.replace('/login');
  }, [router]);

  return { me, error, retry, logout };
}

/**
 * Number of approvals the user may decide (theirs, or as a manager, ADR-059),
 * refreshed periodically and on navigation; `null` when there is none. Among
 * a list cut (ADR-238), at least as many: `+` says so.
 */
export function usePendingApprovals(enabled: boolean, pathname: string): string | null {
  const [pending, setPending] = useState<string | null>(null);

  const refresh = useCallback(() => {
    api
      .get<ApprovalList>('/approvals')
      .then((r) => {
        const count = r.approvals.filter((a) => a.canDecide).length;
        setPending(count === 0 ? null : `${count}${r.cutAt === null ? '' : '+'}`);
      })
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    if (!enabled) return;
    refresh();
    const timer = setInterval(refresh, PENDING_REFRESH_MS);
    return () => clearInterval(timer);
  }, [enabled, refresh, pathname]);

  return pending;
}
