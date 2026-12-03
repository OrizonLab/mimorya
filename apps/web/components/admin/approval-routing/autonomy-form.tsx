'use client';

import { Button, Card, ErrorNote, Radio } from '@/components/ui';
import {
  api,
  useAction,
  type AutonomyLevel,
  type AutonomyUpdate,
  type AutonomyView,
} from '@/lib/api';
import { AUTONOMY_LABELS } from '@/lib/labels';
import { useSyncedState } from '@/lib/use-synced-state';

/** What each offered level lets the assistant do, said to whom chooses it. */
const EFFECTS: Partial<Record<AutonomyLevel, string>> = {
  read_only: 'L’assistant lit, sans rien préparer ni modifier : tout le reste est refusé.',
  propose:
    'L’assistant lit et prépare des brouillons ; une action qui modifierait des données, partirait hors de l’entreprise ou ne se déferait pas est refusée.',
  execute_with_approval:
    'L’assistant lit et prépare seul ; chaque action qui modifie des données, part hors de l’entreprise ou ne se défait pas attend une validation.',
};

/** Chooses the level the company's requests start at (ADR-240). */
export function AutonomyForm({ data, onSaved }: { data: AutonomyView; onSaved: () => void }) {
  // Started again from each reloaded setting (ADR-041).
  const [chosen, setChosen] = useSyncedState(data.level);
  const action = useAction();

  async function save() {
    const body = { level: chosen } satisfies AutonomyUpdate;
    if (await action.run(() => api.put('/admin/autonomy', body))) onSaved();
  }

  return (
    <Card className="flex flex-col gap-3 p-4">
      <p className="font-medium">Niveau d’autonomie de l’assistant</p>
      <p className="text-sm">
        Les demandes partent à ce niveau, qu’elles viennent d’une conversation, d’une tâche
        planifiée, d’une mission, d’une messagerie ou d’un déclencheur. Une demande déjà partie
        garde le sien.
      </p>
      <fieldset className="flex flex-col gap-2">
        <legend className="sr-only">Niveau d’autonomie de l’assistant</legend>
        {data.offered.map((level) => (
          <label key={level} className="flex cursor-pointer gap-3 text-sm">
            <Radio
              name="autonomy-level"
              className="mt-0.5"
              checked={chosen === level}
              onChange={() => setChosen(level)}
            />
            <span className="flex flex-col gap-0.5">
              <span className="font-medium">{AUTONOMY_LABELS[level]}</span>
              <span className="text-muted">{EFFECTS[level]}</span>
            </span>
          </label>
        ))}
      </fieldset>
      {!data.offered.includes(data.level) && (
        <p className="text-xs text-muted">
          Le niveau actuel, « {AUTONOMY_LABELS[data.level]} », n’est plus proposé : aucun outil
          n’est déclaré autonome, il agit comme « Exécution après validation ». Choisissez un des
          niveaux ci-dessus.
        </p>
      )}
      <p className="text-xs text-muted">
        Quel que soit le niveau, les droits de la personne pour qui l’assistant agit s’appliquent
        d’abord. Un outil qui exige toujours une validation la demande, dès que le niveau le laisse
        s’exécuter.
      </p>
      {action.error && <ErrorNote message={action.error} />}
      <Button
        className="w-fit"
        loading={action.pending}
        disabled={chosen === data.level}
        onClick={save}
      >
        Enregistrer le niveau
      </Button>
    </Card>
  );
}
