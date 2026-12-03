'use client';

import { useState } from 'react';
import { Badge, Button, Card, ErrorNote, Field, Input, Loaded, Radio } from '@/components/ui';
import {
  api,
  useAction,
  useApiData,
  type Action,
  type ModelPresetChoice,
  type ModelPresetView,
  type ModelPresetsView,
} from '@/lib/api';

const PRESETS = '/admin/llm/presets';
const CUSTOM = 'custom';

/** The model's level as a person chooses it (ADR-230): three presets, or
 * « Personnalisé », which opens the advanced settings. */
export function PresetSection({
  onApplied,
  onCustom,
}: {
  onApplied: () => void;
  onCustom: () => void;
}) {
  const state = useApiData<ModelPresetsView>(PRESETS);
  // Held here, a refusal stays said when the level set changed meanwhile
  // and the form starts over from it.
  const action = useAction();
  return (
    <Loaded state={state}>
      {(data) => (
        <PresetForm
          // Read again, the choice starts over from what is set.
          key={data.current}
          data={data}
          action={action}
          onApplied={() => {
            state.reload();
            onApplied();
          }}
          onRefused={state.reload}
          onCustom={onCustom}
        />
      )}
    </Loaded>
  );
}

function PresetForm({
  data,
  action,
  onApplied,
  onRefused,
  onCustom,
}: {
  data: ModelPresetsView;
  action: Action;
  onApplied: () => void;
  /** Refused, what is set may have changed: the question is read again. */
  onRefused: () => void;
  onCustom: () => void;
}) {
  const initial = data.current === 'unset' ? data.suggested : data.current;
  const [chosen, setChosen] = useState(initial);
  const [apiKey, setApiKey] = useState('');
  const preset = data.presets.find((p) => p.key === chosen);
  const needsKey = preset !== undefined && !preset.onSupply;
  const changed = chosen !== data.current;

  async function apply() {
    if (!preset) return;
    // What it would replace or remove, said by the server: asked first,
    // and sent back as accepted.
    if (preset.confirmation !== null && !window.confirm(preset.confirmation)) return;
    const done = await action.run(() =>
      api.put('/admin/llm/preset', {
        preset: preset.key,
        // Only a level that takes the company's own key is sent one.
        apiKey: needsKey && apiKey.trim() !== '' ? apiKey.trim() : null,
        confirmed: preset.confirmation,
      } satisfies ModelPresetChoice),
    );
    if (done) {
      setApiKey('');
      onApplied();
    } else {
      onRefused();
    }
  }

  return (
    <Card className="flex flex-col gap-4 p-4">
      <div>
        <h2 id="model-level" className="font-medium">
          Niveau du modèle d’IA
        </h2>
        <p className="text-sm text-muted">
          Choisissez un niveau : la plateforme règle pour vous le modèle et ce qui reprend une
          réponse refusée par le contrôle.
        </p>
      </div>
      <div role="radiogroup" aria-labelledby="model-level" className="grid gap-2 sm:grid-cols-2">
        {data.presets.map((option) => (
          <PresetOption
            key={option.key}
            option={option}
            current={data.current === option.key}
            checked={chosen === option.key}
            onChoose={() => setChosen(option.key)}
          />
        ))}
        <label className="flex cursor-pointer gap-3 rounded-lg border border-line p-3 has-[:checked]:border-accent">
          <Radio
            name="model-preset"
            checked={chosen === CUSTOM}
            onChange={() => {
              setChosen(CUSTOM);
              onCustom();
            }}
          />
          <span className="flex flex-col gap-1 text-sm">
            <span className="flex flex-wrap items-center gap-2 font-medium">
              Personnalisé
              {data.current === CUSTOM && <Badge tone="accent">Actuel</Badge>}
            </span>
            <span className="text-muted">
              Vos propres réglages, dans « Réglages avancés » ci-dessous.
            </span>
          </span>
        </label>
      </div>
      {/* Outside the choice: refused, the form may start over on the level
          set meanwhile, and the refusal is still said. */}
      {action.error && <ErrorNote message={action.error} />}
      {preset && changed && (
        <div className="flex flex-col gap-3">
          {needsKey && (
            <>
              {data.onOperatorKey && (
                <p className="text-sm text-muted">
                  Ce niveau demande votre propre clé d’Anthropic : vos demandes ne passeront plus
                  par le modèle que vous fournit l’exploitant.
                </p>
              )}
              {data.secretsAvailable ? (
                <Field
                  label={
                    data.keyStored
                      ? 'Clé d’API d’Anthropic (laisser vide pour conserver la clé enregistrée)'
                      : 'Clé d’API d’Anthropic'
                  }
                >
                  <Input
                    type="password"
                    autoComplete="off"
                    maxLength={500}
                    value={apiKey}
                    onChange={(e) => setApiKey(e.target.value)}
                  />
                </Field>
              ) : (
                <p className="text-sm text-muted">
                  Ce serveur ne conserve pas de clé : ce niveau ne peut pas être choisi ici.
                </p>
              )}
            </>
          )}
          <Button
            className="w-fit"
            loading={action.pending}
            disabled={needsKey && !data.secretsAvailable}
            onClick={() => void apply()}
          >
            Appliquer « {preset.label} »
          </Button>
        </div>
      )}
    </Card>
  );
}

function PresetOption({
  option,
  current,
  checked,
  onChoose,
}: {
  option: ModelPresetView;
  current: boolean;
  checked: boolean;
  onChoose: () => void;
}) {
  const budget =
    option.escalationBudgetMicros === null
      ? null
      : Math.round(option.escalationBudgetMicros / 1_000_000);
  return (
    <label className="flex cursor-pointer gap-3 rounded-lg border border-line p-3 has-[:checked]:border-accent">
      <Radio name="model-preset" checked={checked} onChange={onChoose} />
      <span className="flex flex-col gap-1 text-sm">
        <span className="flex flex-wrap items-center gap-2 font-medium">
          {option.label}
          <span aria-hidden className="text-muted">
            {'€'.repeat(option.cost)}
          </span>
          <span className="sr-only">Coût : {option.cost} sur 3</span>
          {current && <Badge tone="accent">Actuel</Badge>}
        </span>
        <span>
          {option.modelName}
          {option.escalationModelName &&
            `, repris par ${option.escalationModelName} (${budget} USD par mois et ${option.escalationPerRun} fois par demande au plus)`}
        </span>
        <span className="text-muted">{option.summary}</span>
      </span>
    </label>
  );
}
