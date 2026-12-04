'use client';

import { useId, type FormEvent } from 'react';
import { Button, Card, ErrorNote, Field, Input, Loaded } from '@/components/ui';
import {
  api,
  useAction,
  useApiData,
  type HourlyCostUpdate,
  type HourlyCostView,
} from '@/lib/api';
import { useSyncedState } from '@/lib/use-synced-state';

const HOURLY_COST = '/admin/hourly-cost';

/**
 * The average loaded hourly cost of the company's people, which turns the
 * hours the assistant is estimated to save into euros (ADR-245). Without
 * it, the time saved is said in hours alone.
 */
export function HourlyCostSection() {
  const state = useApiData<HourlyCostView>(HOURLY_COST);
  return (
    <Loaded state={state}>
      {(data) => <HourlyCostForm data={data} onSaved={state.reload} />}
    </Loaded>
  );
}

function HourlyCostForm({ data, onSaved }: { data: HourlyCostView; onSaved: () => void }) {
  // Started again from each reloaded setting (ADR-041).
  const [euros, setEuros] = useSyncedState(data.euros?.toString() ?? '');
  const action = useAction();
  const hintId = useId();
  const typed = euros.trim();
  const unchanged = typed === (data.euros?.toString() ?? '');

  async function submit(event: FormEvent) {
    event.preventDefault();
    const body = { euros: typed === '' ? null : Number(typed) } satisfies HourlyCostUpdate;
    if (await action.run(() => api.put(HOURLY_COST, body))) onSaved();
  }

  return (
    <Card className="p-4">
      <form aria-label="Coût horaire moyen" onSubmit={submit} className="flex flex-col gap-3">
        <p className="font-medium">Coût horaire moyen</p>
        <Field label="Coût horaire moyen chargé (euros)">
          <Input
            aria-describedby={hintId}
            type="number"
            inputMode="numeric"
            min={data.min}
            max={data.max}
            step={1}
            value={euros}
            onChange={(e) => setEuros(e.target.value)}
            className="max-w-40"
          />
        </Field>
        <p id={hintId} className="text-xs text-muted">
          Salaire et charges d’une heure de travail, en moyenne dans l’entreprise : il convertit en
          euros les heures que l’assistant est estimé faire gagner. Laissé vide, le temps gagné est
          dit en heures seulement. De {data.min} à {data.max} euros.
        </p>
        {action.error && <ErrorNote message={action.error} />}
        <div>
          <Button type="submit" loading={action.pending} disabled={unchanged}>
            Enregistrer
          </Button>
        </div>
      </form>
    </Card>
  );
}
