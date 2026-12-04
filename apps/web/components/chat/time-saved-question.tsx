'use client';

import { Clock } from 'lucide-react';
import { useId, useState } from 'react';
import { cx } from '@/components/ui';
import { api, ApiError, type RequestFeedback, type TimeSavedInput } from '@/lib/api';
import { useSyncedState } from '@/lib/use-synced-state';

/** The answers offered, in minutes (ADR-245). */
const ANSWERS: { minutes: number; label: string }[] = [
  { minutes: 0, label: 'Non' },
  { minutes: 5, label: '~5 min' },
  { minutes: 15, label: '~15 min' },
  { minutes: 30, label: '~30 min' },
  { minutes: 60, label: '1 h ou plus' },
];

/**
 * The person's own estimate of the time a request saved them (ADR-245),
 * asked under its answer once it came to its end: optional, never recalled,
 * one answer per request, changed by pressing another. Each answer is a
 * button that says whether it is the one given, so moving through them with
 * the keyboard sends nothing.
 */
export function TimeSavedQuestion({ feedback }: { feedback: RequestFeedback }) {
  const [given, setGiven] = useSyncedState(feedback.minutes);
  const [sending, setSending] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const questionId = useId();

  async function answer(minutes: number) {
    if (sending !== null || minutes === given) return;
    setSending(minutes);
    setError(null);
    try {
      const saved = await api.put<RequestFeedback>(`/runs/${feedback.runId}/time-saved`, {
        minutes,
      } satisfies TimeSavedInput);
      setGiven(saved.minutes);
    } catch (e) {
      setError(e instanceof ApiError ? e.message : 'Réponse non enregistrée');
    } finally {
      setSending(null);
    }
  }

  return (
    <div className="flex flex-col gap-1 px-1 text-xs text-muted">
      <div
        role="group"
        aria-labelledby={questionId}
        className="flex flex-wrap items-center gap-1.5"
      >
        <span id={questionId} className="mr-1 inline-flex items-center gap-1">
          <Clock className="size-3" aria-hidden />
          Cette réponse vous a-t-elle fait gagner du temps ?
        </span>
        {ANSWERS.map((a) => (
          <button
            key={a.minutes}
            type="button"
            aria-pressed={given === a.minutes}
            aria-busy={sending === a.minutes}
            disabled={sending !== null}
            onClick={() => void answer(a.minutes)}
            className={cx(
              'rounded-full border px-2 py-0.5 transition-colors',
              'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent',
              given === a.minutes
                ? 'border-accent bg-accent-soft text-fg'
                : 'border-line hover:border-muted hover:text-fg',
            )}
          >
            {a.label}
          </button>
        ))}
      </div>
      <p role="status" className={cx(error ? 'text-danger' : given === null && 'sr-only')}>
        {error ??
          (given !== null ? 'Merci, votre réponse est notée ; vous pouvez la changer.' : '')}
      </p>
    </div>
  );
}
