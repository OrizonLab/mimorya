'use client';

import { useState, type FormEvent } from 'react';
import { Button, ErrorNote, Field, Input } from '@/components/ui';
import {
  api,
  useAction,
  type CatalogApplication,
  type CatalogConnectorAdded,
  type CatalogConnectorAddition,
} from '@/lib/api';

/**
 * Adds an application of the catalogue (ADR-248), with what its
 * authorization asks: nothing when the platform registers itself, the
 * client created at the publisher, or a token; its steps at the publisher,
 * the return address it must accept and what to know first said above.
 * Without the master key, a client's secret is not asked: it would not be
 * kept.
 */
export function CatalogAdditionForm({
  application,
  redirectUri,
  secretsAvailable,
  onCancel,
  onAdded,
}: {
  application: CatalogApplication;
  redirectUri: string;
  secretsAvailable: boolean;
  onCancel: () => void;
  onAdded: (added: CatalogConnectorAdded) => void;
}) {
  const [token, setToken] = useState('');
  const [clientId, setClientId] = useState('');
  const [clientSecret, setClientSecret] = useState('');
  const action = useAction();
  const kind = application.authorization;

  async function submit(event: FormEvent) {
    event.preventDefault();
    const body = {
      key: application.key,
      token: kind === 'token' ? token.trim() : undefined,
      clientId: kind === 'client' ? clientId.trim() : undefined,
      clientSecret:
        kind === 'client' && secretsAvailable ? clientSecret.trim() || undefined : undefined,
    } satisfies CatalogConnectorAddition;
    const added = await action.run(() =>
      api.post<CatalogConnectorAdded>('/admin/connector-catalog/additions', body),
    );
    if (added) onAdded(added);
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-3 border-t border-line pt-3">
      {application.note && (
        <p className="rounded-lg bg-accent-soft p-2 text-xs">
          <span className="font-medium">À savoir : </span>
          {application.note}
        </p>
      )}
      {application.steps && <p className="text-xs">{application.steps}</p>}
      {kind === 'client' && (
        <>
          <Field label="Adresse de retour à donner à l’éditeur">
            <Input readOnly value={redirectUri} onFocus={(event) => event.target.select()} />
          </Field>
          <Field label="Identifiant du client">
            <Input
              required
              autoComplete="off"
              value={clientId}
              onChange={(event) => setClientId(event.target.value)}
            />
          </Field>
          {secretsAvailable ? (
            <Field label="Secret du client (vide pour un client public)">
              <Input
                type="password"
                autoComplete="off"
                value={clientSecret}
                onChange={(event) => setClientSecret(event.target.value)}
              />
            </Field>
          ) : (
            <p className="text-xs text-muted">
              Sans clé maîtresse, créez un client public, sans secret : un secret ne serait pas
              conservé.
            </p>
          )}
        </>
      )}
      {kind === 'token' && (
        <Field label="Jeton">
          <Input
            type="password"
            required
            autoComplete="off"
            value={token}
            onChange={(event) => setToken(event.target.value)}
          />
        </Field>
      )}
      {kind === 'registered' && (
        <p className="text-xs text-muted">
          Rien à saisir : la plateforme s’enregistre elle-même auprès de {application.publisher}.
        </p>
      )}
      <p className="text-xs text-muted">
        Ses outils s’ajoutent à l’assistant comme ceux d’un serveur MCP :{' '}
        <span className="break-all font-mono">{application.url}</span>
      </p>
      {action.error && <ErrorNote message={action.error} />}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" loading={action.pending}>
          Confirmer l’ajout
        </Button>
        <Button type="button" variant="ghost" onClick={onCancel} disabled={action.pending}>
          Annuler
        </Button>
      </div>
    </form>
  );
}
