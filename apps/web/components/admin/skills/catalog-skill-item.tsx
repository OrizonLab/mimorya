'use client';

import { Plus } from 'lucide-react';
import { Badge, Button, ErrorNote } from '@/components/ui';
import { api, useAction, type CatalogSkillView, type SkillCatalogAddition } from '@/lib/api';
import { formatMinutes } from '@/lib/format';
import { CatalogUpdate } from './catalog-update';

/**
 * One skill of the catalogue (ADR-233): what it does, a request it covers,
 * and either the button that adds it or what the company holds of its name,
 * with the catalogue's newer version when there is one (ADR-235).
 */
export function CatalogSkillItem({
  pack,
  skill,
  onChanged,
}: {
  pack: string;
  skill: CatalogSkillView;
  onChanged: () => void;
}) {
  const action = useAction();

  async function add() {
    const body = { pack, skill: skill.name } satisfies SkillCatalogAddition;
    if (await action.run(() => api.post('/admin/skill-catalog/additions', body))) onChanged();
  }

  return (
    <li className="rounded-lg bg-surface-2 p-3 text-sm">
      <div className="flex flex-wrap items-start gap-2">
        <div className="min-w-0 flex-1">
          <p>{skill.description}</p>
          <p className="mt-1 text-xs text-muted">Par exemple : « {skill.suggestion} »</p>
          <p className="mt-1 text-xs text-muted">
            <span className="font-mono">{skill.name}</span> · {skill.cases} cas d’évaluation ·{' '}
            {skill.qualityCriteria.length} critère{skill.qualityCriteria.length > 1 ? 's' : ''} de
            qualité
            {skill.minutesSaved !== null && (
              <> · temps gagné estimé : {formatMinutes(skill.minutesSaved)} par utilisation</>
            )}
          </p>
        </div>
        <Held skill={skill} />
        {!skill.held && (
          <Button
            variant="secondary"
            className="px-2 py-1"
            loading={action.pending}
            aria-label={`Ajouter « ${skill.name} »`}
            onClick={() => void add()}
          >
            <Plus className="size-4" aria-hidden /> Ajouter
          </Button>
        )}
      </div>
      <CatalogUpdate pack={pack} skill={skill} onPrepared={onChanged} />
      {action.error && <ErrorNote message={action.error} />}
    </li>
  );
}

/** What the company holds of the skill's name, when it holds it. */
function Held({ skill }: { skill: CatalogSkillView }) {
  const held = skill.held;
  if (!held) return null;
  if (!held.fromCatalog) {
    return (
      <p className="text-xs text-muted">Une compétence de votre entreprise porte déjà ce nom.</p>
    );
  }
  return held.status === 'active' ? (
    <Badge tone="ok">Ajoutée</Badge>
  ) : (
    <Badge>Ajoutée, retirée</Badge>
  );
}
