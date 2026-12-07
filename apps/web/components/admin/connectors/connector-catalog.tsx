'use client';

import { useState } from 'react';
import { EmptyState, Field, Help, Input, Loaded, Select } from '@/components/ui';
import { useApiData, type CatalogApplication, type ConnectorCatalog } from '@/lib/api';
import { CatalogApplicationItem } from './catalog-application';

/**
 * The catalogue of connectors (ADR-248): popular applications whose
 * publisher runs its own MCP server, found by their name or their category,
 * each added in one click with what its authorization asks.
 */
export function ConnectorCatalogSection({ onChanged }: { onChanged: () => void }) {
  const state = useApiData<ConnectorCatalog>('/admin/connector-catalog');
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('');
  const changed = () => {
    state.reload();
    onChanged();
  };
  return (
    <section aria-labelledby="connector-catalog-title" className="flex flex-col gap-3">
      <div>
        <h2 id="connector-catalog-title" className="font-medium">
          Catalogue d’applications
        </h2>
        <p className="text-sm text-muted">
          Des applications courantes, reliées à l’assistant en un clic par le serveur que leur
          éditeur met à disposition.
        </p>
        <Help>
          <p>
            Chaque fiche dit comment l’application s’autorise. Le plus souvent, la plateforme
            s’enregistre elle-même chez l’éditeur : rien à saisir, et chaque personne relie ensuite
            son propre compte depuis « Mon compte », avec ses propres accès.
          </p>
          <p>
            Certaines applications demandent d’abord de créer un client ou un jeton chez l’éditeur :
            la fiche dit où, et l’adresse de retour à lui donner. Un jeton sert à toute
            l’entreprise, avec les accès de qui l’a créé.
          </p>
          <p>
            Ce que répond une application reste une donnée : elle ne change ni les permissions ni
            les règles de l’assistant, et ses actions passent par le circuit de validation.
          </p>
        </Help>
      </div>
      <Loaded state={state}>
        {(catalog) => {
          const shown = catalog.applications.filter(
            (application) =>
              (!category || application.category === category) && matches(application, search),
          );
          return (
            <>
              {!catalog.secretsAvailable && (
                <p className="rounded-lg bg-accent-soft p-2 text-xs">
                  Sans clé maîtresse (MIMORYA_MASTER_KEY), la plateforme ne conserve ni jeton ni
                  secret : seules les applications dont vous créez chez l’éditeur un client public,
                  sans secret, peuvent s’ajouter. L’exploitant de la plateforme la configure.
                </p>
              )}
              <div className="flex flex-wrap gap-3">
                <Field label="Rechercher" className="min-w-0 flex-1 sm:max-w-xs">
                  <Input
                    type="search"
                    value={search}
                    placeholder="GitHub, Notion, facturation…"
                    onChange={(event) => setSearch(event.target.value)}
                  />
                </Field>
                <Field label="Catégorie" className="min-w-0 sm:w-64">
                  <Select value={category} onChange={(event) => setCategory(event.target.value)}>
                    <option value="">Toutes les catégories</option>
                    {categories(catalog.applications).map(([key, label]) => (
                      <option key={key} value={key}>
                        {label}
                      </option>
                    ))}
                  </Select>
                </Field>
              </div>
              {shown.length === 0 ? (
                <EmptyState title="Aucune application ne correspond à cette recherche" />
              ) : (
                <ul className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
                  {shown.map((application) => (
                    <CatalogApplicationItem
                      key={application.key}
                      application={application}
                      redirectUri={catalog.oauthRedirectUri}
                      secretsAvailable={catalog.secretsAvailable}
                      onChanged={changed}
                    />
                  ))}
                </ul>
              )}
            </>
          );
        }}
      </Loaded>
    </section>
  );
}

/** The categories of `applications`, each once, in the catalogue's order. */
function categories(applications: CatalogApplication[]): [string, string][] {
  const seen = new Map<string, string>();
  for (const application of applications) {
    if (!seen.has(application.category)) {
      seen.set(application.category, application.categoryLabel);
    }
  }
  return [...seen.entries()];
}

/** Whether `application` answers `search`: its name, publisher, summary or category. */
function matches(application: CatalogApplication, search: string): boolean {
  const words = fold(search).split(/\s+/).filter(Boolean);
  const text = fold(
    `${application.name} ${application.publisher} ${application.summary} ${application.categoryLabel}`,
  );
  return words.every((word) => text.includes(word));
}

/** `text` in lower case, without its accents. */
function fold(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase();
}
