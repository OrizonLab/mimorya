'use client';

import { useApiData, type Welcome } from '@/lib/api';

/**
 * The welcome's suggestions for whoever may converse (ADR-236): those of the
 * company's active skills from the catalogue first, two at most as the API
 * gives them, then the platform's `requests` to make two, then `last`.
 * Shown once the API has answered; on a failure, the platform's alone.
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
  const first = [...skills, ...requests.filter((s) => !skills.includes(s))].slice(0, 2);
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
