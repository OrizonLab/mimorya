'use client';

import { RefreshCw } from 'lucide-react';
import { Button, ErrorNote } from '@/components/ui';
import { api, useAction, type CatalogSkillView, type SkillCatalogUpdate } from '@/lib/api';

/** The catalogue holds a newer version than the one the company took (ADR-235). */
export function newerInCatalogue(skill: CatalogSkillView): boolean {
  const held = skill.held;
  return !!held?.fromCatalog && (held.catalogVersion ?? 0) < skill.version;
}

/**
 * The catalogue's newer version of a skill the company added (ADR-235):
 * prepared as a draft of the company's skill, which it evaluates and
 * activates as any other version; or, once prepared, the version to activate.
 */
export function CatalogUpdate({
  pack,
  skill,
  onPrepared,
}: {
  pack: string;
  skill: CatalogSkillView;
  onPrepared: () => void;
}) {
  const action = useAction();
  const held = skill.held;
  if (!held?.fromCatalog) return null;

  async function prepare() {
    const body = { pack, skill: skill.name } satisfies SkillCatalogUpdate;
    if (await action.run(() => api.post('/admin/skill-catalog/updates', body))) onPrepared();
  }

  if (held.preparedVersion !== null) {
    return (
      <p className="mt-2 text-xs text-muted">
        Version {skill.version} du catalogue préparée : évaluez puis activez la version{' '}
        {held.preparedVersion} de la compétence, plus haut.
      </p>
    );
  }
  if (!newerInCatalogue(skill)) return null;
  return (
    <div className="mt-2 flex flex-col gap-2 rounded-lg border border-line p-2 text-xs">
      <p>
        Le catalogue a une version {skill.version} de cette compétence. Préparée, elle s’ajoute en
        brouillon à la vôtre : la version active ne change pas tant que vous ne l’activez pas.
      </p>
      {held.changedActive && (
        <p className="text-muted">
          Votre version active a été écrite par votre entreprise : celle du catalogue ne reprend pas
          vos changements.
        </p>
      )}
      <div>
        <Button
          variant="secondary"
          className="px-2 py-1"
          loading={action.pending}
          aria-label={`Préparer la version ${skill.version} de « ${skill.name} »`}
          onClick={() => void prepare()}
        >
          <RefreshCw className="size-4" aria-hidden /> Préparer la version {skill.version}
        </Button>
      </div>
      {action.error && <ErrorNote message={action.error} />}
    </div>
  );
}
