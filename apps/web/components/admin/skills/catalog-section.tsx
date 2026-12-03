'use client';

import { Card, Loaded } from '@/components/ui';
import type { ApiData, SkillCatalog } from '@/lib/api';
import { CatalogSkillItem } from './catalog-skill-item';
import { newerInCatalogue } from './catalog-update';

/**
 * The platform's catalogue of skills (ADR-233): packs written for a trade,
 * each skill added to the company in one click, its first version active;
 * the catalogue's newer versions of the skills added said first (ADR-235).
 */
export function CatalogSection({
  state,
  onChanged,
}: {
  state: ApiData<SkillCatalog>;
  onChanged: () => void;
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
        {(catalog) => (
          <>
            <Newer catalog={catalog} />
            {catalog.packs.map((pack) => (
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
                        onChanged={onChanged}
                      />
                    ))}
                  </ul>
                </section>
              </Card>
            ))}
          </>
        )}
      </Loaded>
    </section>
  );
}

/** How many skills the company added have a newer version in the catalogue. */
function Newer({ catalog }: { catalog: SkillCatalog }) {
  const count = catalog.packs.flatMap((pack) => pack.skills).filter(newerInCatalogue).length;
  if (count === 0) return null;
  return (
    <p className="rounded-lg bg-accent-soft p-3 text-sm">
      {count === 1
        ? '1 compétence que vous avez ajoutée a une nouvelle version dans le catalogue.'
        : `${count} compétences que vous avez ajoutées ont une nouvelle version dans le catalogue.`}
    </p>
  );
}
