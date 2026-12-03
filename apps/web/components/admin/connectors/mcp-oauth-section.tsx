'use client';

import { useState } from 'react';
import { Badge, Button, ErrorNote } from '@/components/ui';
import {
  api,
  useAction,
  type ConnectorView,
  type McpOAuthHolder,
  type OAuthAuthorizationStart,
} from '@/lib/api';
import { authorizationSummary, formatDate } from '@/lib/format';
import { McpOAuthForm } from './mcp-oauth-form';
import { PersonAuthorizedState, holderChange } from './mcp-oauth-holder';
import { REGISTERED_CLIENT_STAYS } from './registered-client';
import { NO_REVOCATION, REVOCATION_ASKED } from './revocation-words';

/**
 * An MCP server's OAuth on its card (ADR-171): declared or not, what was
 * found (its authorization server, the client, typed or registered by the
 * platform itself with when its secret expires, ADR-173, the scopes), its
 * authorization and its renewal; authorized at the authorization server,
 * where the browser goes and comes back to the administration, and
 * withdrawn. One each person authorizes for themself says how many did
 * (ADR-174); who authorizes it is changed here. A declaration that no
 * longer reads is withdrawn first. The form declares again only what it
 * was opened on (ADR-176): its version is kept here, where it survives the
 * form being drawn anew when the list read since changes the card.
 */
export function McpOAuthSection({
  connector,
  redirectUri,
  secretsAvailable,
  onChanged,
}: {
  connector: ConnectorView;
  redirectUri: string;
  secretsAvailable: boolean;
  onChanged: () => void;
}) {
  const [declaring, setDeclaring] = useState(false);
  const [opened, setOpened] = useState<string>();
  const action = useAction();
  const oauth = connector.mcp?.oauth ?? null;
  const authorization = oauth?.authorization ?? null;
  const base = `/admin/connectors/${connector.id}/oauth`;

  async function remove(path: string, question: string) {
    if (!window.confirm(question)) return;
    if (await action.run(() => api.delete(path))) onChanged();
  }

  // The browser leaves for the authorization server, the attempt sealed in
  // its cookie; it comes back to the administration.
  async function authorize() {
    const started = await action.run(() =>
      api.post<OAuthAuthorizationStart>(`${base}/authorization`, {}),
    );
    if (started) window.location.assign(started.redirectUrl);
  }

  // Every authorization given goes with the change (ADR-174).
  async function changeHolder() {
    if (!oauth) return;
    const change = holderChange(oauth);
    if (!window.confirm(change.question)) return;
    const body = { perPerson: change.perPerson } satisfies McpOAuthHolder;
    if (await action.run(() => api.put(`${base}/holder`, body))) onChanged();
  }

  if (connector.oauthUnreadable) {
    return (
      <section className="flex flex-col gap-2">
        {/* A state of the server, like its status: not an alert. */}
        <p className="flex flex-wrap items-center gap-2 text-sm">
          <Badge tone="danger">OAuth illisible</Badge>
          <span>Déclaration OAuth illisible : retirez-la, puis déclarez-la de nouveau.</span>
        </p>
        {action.error && <ErrorNote message={action.error} />}
        <div>
          <Button
            variant="secondary"
            loading={action.pending}
            onClick={() => remove(base, 'Retirer la déclaration OAuth illisible de ce serveur ?')}
          >
            Retirer la déclaration OAuth
          </Button>
        </div>
      </section>
    );
  }

  function startDeclaring() {
    setOpened(connector.mcp?.oauthVersion);
    setDeclaring(true);
  }

  const form = declaring && (
    <McpOAuthForm
      connector={connector}
      opened={opened}
      redirectUri={redirectUri}
      secretsAvailable={secretsAvailable}
      onDone={(changed) => {
        setDeclaring(false);
        if (changed) onChanged();
      }}
    />
  );

  if (!oauth) {
    return declaring ? (
      <section className="flex flex-col gap-2 rounded-md border border-line p-3">
        <p className="text-sm font-medium">Autorisation OAuth</p>
        {form}
      </section>
    ) : (
      <div>
        <Button variant="ghost" onClick={startDeclaring}>
          Déclarer OAuth
        </Button>
      </div>
    );
  }

  const proof =
    oauth.clientAuth === 'none'
      ? 'client public'
      : oauth.clientSecretStored
        ? 'secret enregistré'
        : 'secret absent';
  const client = oauth.registered
    ? `enregistré par la plateforme, ${proof}${
        oauth.clientSecretExpiresAt
          ? `, secret valable jusqu’au ${formatDate(oauth.clientSecretExpiresAt)}`
          : ''
      }`
    : proof;
  return (
    <section className="flex flex-col gap-2 rounded-md border border-line p-3 text-sm">
      <p className="font-medium">Autorisation OAuth</p>
      <p className="text-muted">
        Serveur d’autorisation <code>{oauth.issuer}</code> · client <code>{oauth.clientId}</code> (
        {client}) · portées{' '}
        {oauth.scopes.length > 0 ? <code>{oauth.scopes.join(' ')}</code> : 'aucune'}
      </p>
      {oauth.perPerson ? (
        <PersonAuthorizedState oauth={oauth} />
      ) : authorization ? (
        <p className="flex flex-wrap items-center gap-2">
          <Badge tone="ok">Autorisé</Badge>
          <span>{authorizationSummary(authorization)}</span>
        </p>
      ) : (
        <p className="flex flex-wrap items-center gap-2">
          <Badge tone="warn">Non autorisé</Badge>
          <span className="text-muted">
            Les demandes n’ont pas les outils de ce serveur tant qu’il n’est pas autorisé.
          </span>
        </p>
      )}
      {!oauth.revocable && (
        <p className="text-xs text-muted">
          Aucun point de révocation n’est connu pour ce serveur d’autorisation : quand la plateforme
          laisse ses jetons, retirez aussi l’accord chez lui.
        </p>
      )}
      {authorization?.renewalFailure && (
        <ErrorNote message={`Dernier renouvellement échoué : ${authorization.renewalFailure}`} />
      )}
      {action.error && <ErrorNote message={action.error} />}
      {!declaring && (
        <div className="flex flex-wrap gap-2">
          {!oauth.perPerson && (
            <Button variant="secondary" loading={action.pending} onClick={authorize}>
              {authorization ? 'Autoriser de nouveau' : 'Autoriser'}
            </Button>
          )}
          {!oauth.perPerson && authorization && (
            <Button
              variant="secondary"
              disabled={action.pending}
              onClick={() =>
                remove(
                  `${base}/authorization`,
                  `Retirer l’autorisation ? Les demandes n’auront plus les outils de ce serveur ; ${
                    oauth.revocable ? REVOCATION_ASKED : NO_REVOCATION
                  }.`,
                )
              }
            >
              Retirer l’autorisation
            </Button>
          )}
          <Button variant="ghost" disabled={action.pending} onClick={changeHolder}>
            {holderChange(oauth).label}
          </Button>
          <Button variant="ghost" disabled={action.pending} onClick={startDeclaring}>
            Modifier la déclaration
          </Button>
          <Button
            variant="danger"
            disabled={action.pending}
            onClick={() =>
              remove(
                base,
                `Retirer OAuth de ce serveur, avec le secret du client et ${
                  oauth.perPerson ? 'les autorisations des personnes' : 'l’autorisation'
                } ?${oauth.registered ? ` ${REGISTERED_CLIENT_STAYS}` : ''}`,
              )
            }
          >
            Retirer OAuth
          </Button>
        </div>
      )}
      {form}
    </section>
  );
}
