'use client';

import { useApiData, type Welcome } from '@/lib/api';

/**
 * The welcome's suggestions for whoever may converse (ADR-236): those of the
 * company's active skills from the catalogue first, then the platform's
 * `requests`, in as many places as they fill (two, as many as the API gives
 * the skills), then `last`; each text once. Shown once the API has
 * answered; on a failure, the platform's alone.
 */
export function WelcomeSuggestions({
  requests,
  last,
  onPick,
}: {
  requests: readonly string[];
  last: string;
  onPick: (text: string) => void;
}) {
  const { data, error } = useApiData<Welcome>('/welcome');
  if (!data && !error) return null;
  const skills = data?.suggestions.map((s) => s.text) ?? [];
  const first = [...new Set([...skills, ...requests])]
    .filter((s) => s !== last)
    .slice(0, requests.length);
  return <SuggestionButtons suggestions={[...first, last]} onPick={onPick} />;
}

/** Each suggestion a button that fills the message. */
export function SuggestionButtons({
  suggestions,
  onPick,
}: {
  suggestions: readonly string[];
  onPick: (text: string) => void;
}) {
  return (
    <div role="group" aria-label="Suggestions" className="mt-6 grid gap-2">
      {suggestions.map((s) => (
        <button
          key={s}
          type="button"
          onClick={() => onPick(s)}
          className="rounded-xl border border-line bg-surface px-4 py-3 text-left text-sm hover:border-accent"
        >
          {s}
        </button>
      ))}
    </div>
  );
}
