'use client';

import { useId, useState, type FormEvent } from 'react';
import { Button, ErrorNote, Field, Input } from '@/components/ui';
import { api, useAction, type SkillTimeSaved, type SkillView } from '@/lib/api';

/**
 * Sets the time one use of a skill is estimated to save (ADR-245): counted
 * for a request that used it and had no answer from its person. Left empty,
 * the skill counts no time.
 */
export function TimeSavedForm({
  skill,
  onDone,
}: {
  skill: SkillView;
  onDone: (changed: boolean) => void;
}) {
  const [minutes, setMinutes] = useState(skill.minutesSaved?.toString() ?? '');
  const action = useAction();
  const hintId = useId();

  async function submit(event: FormEvent) {
    event.preventDefault();
    const typed = minutes.trim();
    const body = { minutesSaved: typed === '' ? null : Number(typed) } satisfies SkillTimeSaved;
    if (await action.run(() => api.put(`/admin/skills/${skill.id}/time-saved`, body))) {
      onDone(true);
    }
  }

  return (
    <form onSubmit={submit} className="mt-2 flex flex-col gap-2 rounded-lg bg-surface-2 p-3">
      <Field label="Temps gagné par utilisation, en minutes">
        <Input
          aria-describedby={hintId}
          type="number"
          inputMode="numeric"
          min={1}
          max={480}
          step={1}
          value={minutes}
          onChange={(e) => setMinutes(e.target.value)}
        />
      </Field>
      <p id={hintId} className="text-xs text-muted">
        Une estimation prudente : le temps qu’une personne passerait sans l’assistant, moins celui
        de relire sa réponse. Laissé vide, la compétence ne compte aucun temps gagné. Une demande
        dont la personne a dit le temps gagné compte sa réponse plutôt que celui-ci.
      </p>
      {action.error && <ErrorNote message={action.error} />}
      <div className="flex gap-2">
        <Button type="submit" loading={action.pending}>
          Enregistrer le temps gagné
        </Button>
        <Button
          type="button"
          variant="ghost"
          disabled={action.pending}
          onClick={() => onDone(false)}
        >
          Annuler
        </Button>
      </div>
    </form>
  );
}
