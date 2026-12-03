'use client';

import { Card, Loaded } from '@/components/ui';
import type { ApiData, SkillCatalog } from '@/lib/api';
import { CatalogSkillItem } from './catalog-skill-item';

/**
 * The platform's catalogue of skills (ADR-233): packs written for a trade,
 * each skill added to the company in one click, its first version active.
 */
export function CatalogSection({
  state,
  onAdded,
}: {
  state: ApiData<SkillCatalog>;
  onAdded: () => void;
}) {
  return (
    <section aria-labelledby="skill-catalog-title" className="flex flex-col gap-3">
      <div>
        <h2 id="skill-catalog-title" className="font-medium">
          Catalogue
        </h2>
        <p className="text-sm text-muted">
          Des compétences prêtes à l’emploi, écrites pour votre métier : ajoutez celles qui vous
          servent, l’assistant les utilise aussitôt.
        </p>
      </div>
      <Loaded state={state}>
        {(catalog) =>
          catalog.packs.map((pack) => (
            <Card key={pack.key} className="p-4">
              <section aria-labelledby={`pack-${pack.key}`}>
                <h3 id={`pack-${pack.key}`} className="font-medium">
                  {pack.title}
                </h3>
                <p className="mb-3 text-sm text-muted">{pack.description}</p>
                <ul className="flex flex-col gap-2">
                  {pack.skills.map((skill) => (
                    <CatalogSkillItem
                      key={skill.name}
                      pack={pack.key}
                      skill={skill}
                      onAdded={onAdded}
                    />
                  ))}
                </ul>
              </section>
            </Card>
          ))
        }
      </Loaded>
    </section>
  );
}
