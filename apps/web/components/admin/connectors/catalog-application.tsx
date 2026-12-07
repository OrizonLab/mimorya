'use client';

import { ExternalLink, Plus } from 'lucide-react';
import { useState } from 'react';
import { Badge, Button } from '@/components/ui';
import type { CatalogApplication, CatalogConnectorAdded } from '@/lib/api';
import { CatalogAdditionForm } from './catalog-addition-form';

/**
 * One application of the catalogue of connectors (ADR-248): what the
 * assistant reaches there, who publishes it, and either the mark that the
 * company added it or what adds it. Without the master key, only a public
 * client, without a secret, can be added: nothing else would be kept.
 */
export function CatalogApplicationItem({
  application,
  redirectUri,
  secretsAvailable,
  onChanged,
}: {
  application: CatalogApplication;
  redirectUri: string;
  secretsAvailable: boolean;
  onChanged: () => void;
}) {
  const addable = secretsAvailable || application.authorization === 'client';
  const [adding, setAdding] = useState(false);
  // What its addition left to do, said until the tab is left.
  const [outcome, setOutcome] = useState<string | null>(null);
  const titleId = `catalog-${application.key}`;
  return (
    <li
      aria-labelledby={titleId}
      className="flex flex-col gap-2 rounded-lg border border-line bg-surface-2 p-3 text-sm"
    >
      <div className="flex flex-wrap items-start gap-2">
        <div className="min-w-0 flex-1">
          <h3 id={titleId} className="font-medium">
            {application.name}
          </h3>
          <p className="text-xs text-muted">
            {application.publisher} · {application.categoryLabel}
          </p>
        </div>
        {application.added ? (
          <Badge tone="ok">Ajoutée</Badge>
        ) : !addable ? (
          <Badge>Clé maîtresse requise</Badge>
        ) : (
          !adding && (
            <Button
              variant="secondary"
              className="px-2 py-1"
              aria-label={`Ajouter ${application.name}`}
              onClick={() => setAdding(true)}
            >
              <Plus className="size-4" aria-hidden /> Ajouter
            </Button>
          )
        )}
      </div>
      <p>{application.summary}</p>
      <p className="text-xs text-muted">{authorizedBy(application)}</p>
      <a
        href={application.documentation}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-flex w-fit items-center gap-1 text-xs text-accent hover:underline"
      >
        Documentation de l’éditeur <ExternalLink className="size-3" aria-hidden />
      </a>
      {adding && !application.added && (
        <CatalogAdditionForm
          application={application}
          redirectUri={redirectUri}
          secretsAvailable={secretsAvailable}
          onCancel={() => setAdding(false)}
          onAdded={(added) => {
            setAdding(false);
            setOutcome(nextStep(application, added));
            onChanged();
          }}
        />
      )}
      {outcome && (
        <p role="status" className="rounded-lg bg-accent-soft p-2 text-xs">
          {outcome}
        </p>
      )}
    </li>
  );
}

/** How the application is authorized, in one sentence. */
function authorizedBy(application: CatalogApplication): string {
  const who = application.perPerson
    ? 'chaque personne relie son propre compte'
    : 'un administrateur l’autorise pour toute l’entreprise';
  switch (application.authorization) {
    case 'registered':
      return `Rien à saisir : ${who}.`;
    case 'client':
      return `Un client à créer chez l’éditeur, puis ${who}.`;
    case 'token':
      return 'Un jeton à créer chez l’éditeur, qui sert à toute l’entreprise.';
  }
}

/** What is left to do once the application is added. */
function nextStep(application: CatalogApplication, added: CatalogConnectorAdded): string {
  const name = application.name;
  if (added.problem) {
    return `${name} est ajoutée, mais la déclaration de son OAuth a échoué. ${added.problem}. Reprenez-la depuis sa carte, dans la liste des connecteurs.`;
  }
  if (application.authorization === 'token') {
    return `${name} est ajoutée : l’assistant peut s’en servir dès maintenant.`;
  }
  return application.perPerson
    ? `${name} est ajoutée : chaque personne la relie à son compte depuis « Mon compte ».`
    : `${name} est ajoutée : autorisez-la depuis sa carte, dans la liste des connecteurs.`;
}
