'use client';

import { useState } from 'react';
import { Badge, Button, Card, ErrorNote } from '@/components/ui';
import {
  api,
  useAction,
  type ConnectorTest,
  type ConnectorUpdate,
  type ConnectorView,
  type Connectors,
} from '@/lib/api';
import { formatDate } from '@/lib/format';
import { GoogleWorkspaceDetails } from './google-workspace-details';
import { GoogleWorkspaceForm } from './google-workspace-form';
import { MailServerDetails } from './mail-server-details';
import { MailServerForm } from './mail-server-form';
import { McpForm } from './mcp-form';
import { McpOAuthSection } from './mcp-oauth-section';
import { Microsoft365Details } from './microsoft365-details';
import { Microsoft365Form } from './microsoft365-form';
import { RestForm } from './rest-form';
import { ToolPolicies } from './tool-policies';
import { REGISTERED_CLIENT_STAYS } from './registered-client';

const STATUS = {
  untested: { label: 'Non testé', tone: 'neutral' },
  ok: { label: 'Opérationnel', tone: 'ok' },
  error: { label: 'En erreur', tone: 'danger' },
  disabled: { label: 'Désactivé', tone: 'neutral' },
} as const;

/**
 * A REST API's test checks its declaration, without calling it; so does a
 * Microsoft 365 application's or a Google Workspace client's, without
 * reaching their provider, and the standard mail's, without reaching its
 * servers.
 */
const REST_STATUS: Partial<Record<keyof typeof STATUS, { label: string; tone: 'neutral' | 'ok' }>> =
  {
    untested: { label: 'Non vérifiée', tone: 'neutral' },
    ok: { label: 'Déclaration vérifiée', tone: 'ok' },
  };

/**
 * One connector: its state, a test, and what may change here. A REST API's
 * test checks its declaration without calling it (ADR-112, ADR-113), as a
 * Microsoft 365 application's does without reaching Microsoft (ADR-118),
 * and a Google Workspace client's without reaching Google (ADR-124), and
 * the standard mail's without reaching its servers (ADR-205): it says so,
 * rather than a connection it did not make.
 */
export function ConnectorCard({
  connector,
  data,
  onChanged,
}: {
  connector: ConnectorView;
  data: Connectors;
  onChanged: () => void;
}) {
  const [editing, setEditing] = useState(false);
  const [tested, setTested] = useState<ConnectorTest | null>(null);
  // Counts the connection tests: the tool policies start again from each.
  const [tests, setTests] = useState(0);
  const action = useAction();
  const type = data.types.find((t) => t.type === connector.type);
  const rest = connector.rest;
  const microsoft365 = connector.microsoft365;
  const google = connector.googleWorkspace;
  const mail = connector.mailServer;
  // Where people link their accounts: its links go with it.
  const linked = microsoft365 ?? google;
  // Also when its declaration can no longer be read: it is deleted here.
  const isRest = connector.type === 'rest';
  const isMicrosoft365 = connector.type === 'microsoft365';
  const isGoogle = connector.type === 'google_workspace';
  const isMail = connector.type === 'mail_server';
  // Checked without reaching the server.
  const declared = isRest || isMicrosoft365 || isGoogle || isMail;
  const status =
    (declared && REST_STATUS[connector.status]) || (STATUS[connector.status] ?? STATUS.error);
  // Added from the administration: deleted here, and changed while readable
  // (an MCP server whose OAuth declaration no longer reads is deleted too).
  const added = Boolean(connector.mcp) || declared || connector.oauthUnreadable;
  const editable = Boolean(connector.mcp ?? rest ?? linked ?? mail);

  async function test() {
    const result = await action.run(() =>
      api.post<ConnectorTest>(`/admin/connectors/${connector.id}/test`),
    );
    // Counted with its answer, in the same render: the tool policies start
    // again from this test's tools, not from the former ones.
    setTests((n) => n + 1);
    setTested(result);
    onChanged();
  }

  async function toggle() {
    const update = { enabled: !connector.enabled } satisfies ConnectorUpdate;
    if (await action.run(() => api.patch(`/admin/connectors/${connector.id}`, update))) {
      onChanged();
    }
  }

  // The rules of a former test are no rules for what was changed since: a
  // policy dropped by the change would be written back (ADR-113).
  function edit() {
    setTested(null);
    setEditing(true);
  }

  function done(changed: boolean) {
    setEditing(false);
    if (changed) {
      setTested(null);
      onChanged();
    }
  }

  async function remove() {
    const question = linked
      ? `Supprimer ${google ? 'le client' : 'l’application'} « ${connector.name} », son secret et les ${linked.links} compte(s) que les collaborateurs y ont relié(s) ? ${
          // The server says whether the provider revokes their grants when
          // asked (Google) or keeps them (Microsoft, ADR-194).
          linked.revokesGrants
            ? `La plateforme demande à ${google ? 'Google' : 'Microsoft'} de révoquer leurs accords.`
            : `Leurs accords restent chez ${google ? 'Google' : 'Microsoft'} : retirez-les dans ${google ? 'la console d’administration de Google' : 'Microsoft Entra'}.`
        }`
      : mail
        ? `Supprimer la messagerie « ${connector.name} » et les ${mail.accounts} compte(s) que les collaborateurs y ont relié(s), avec leurs mots de passe chiffrés ?`
        : connector.mcp?.oauth
          ? `Supprimer le serveur « ${connector.name} », sa déclaration OAuth, le secret du client et son autorisation ?${
              connector.mcp.oauth.registered ? ` ${REGISTERED_CLIENT_STAYS}` : ''
            }`
          : `Supprimer le connecteur « ${connector.name} » et son jeton ?`;
    if (!window.confirm(question)) return;
    if (await action.run(() => api.delete(`/admin/connectors/${connector.id}`))) onChanged();
  }

  return (
    <Card className="flex flex-col gap-3 p-4">
      <div className="flex flex-wrap items-center gap-2">
        <p className="flex-1 font-medium">{connector.name}</p>
        <Badge>{type?.name ?? connector.type}</Badge>
        {type?.demo && <Badge tone="warn">Démonstration</Badge>}
        <Badge tone={status.tone}>{status.label}</Badge>
      </div>
      {connector.mcp && (
        <p className="text-sm text-muted">
          <code>{connector.mcp.url}</code> · outils <code>mcp_{connector.mcp.prefix}_…</code> ·{' '}
          {connector.mcp.oauth
            ? connector.mcp.oauth.perPerson
              ? 'OAuth, autorisé par chaque personne'
              : connector.mcp.oauth.authorization
                ? 'autorisé par OAuth'
                : 'OAuth déclaré, non autorisé'
            : connector.mcp.tokenStored
              ? 'jeton enregistré'
              : 'sans jeton'}
        </p>
      )}
      {(connector.mcp || connector.oauthUnreadable) && (
        <McpOAuthSection
          connector={connector}
          redirectUri={data.oauthRedirectUri}
          secretsAvailable={data.secretsAvailable}
          onChanged={onChanged}
        />
      )}
      {rest && (
        <p className="text-sm text-muted">
          <code>{rest.url}</code> · outils <code>rest_{rest.prefix}_…</code> ·{' '}
          {rest.operations.length} opération(s) ·{' '}
          {rest.tokenStored
            ? `jeton envoyé en « ${rest.tokenHeader ?? 'Authorization: Bearer'} »`
            : 'sans jeton'}
        </p>
      )}
      {microsoft365 && <Microsoft365Details app={microsoft365} />}
      {google && <GoogleWorkspaceDetails app={google} />}
      {mail && <MailServerDetails mail={mail} />}
      {connector.lastError && connector.status === 'error' && !tested && (
        <ErrorNote message={`Dernier démarrage : ${connector.lastError}`} />
      )}
      <p className="text-xs text-muted">Modifié le {formatDate(connector.updatedAt)}</p>
      {action.error && <ErrorNote message={action.error} />}
      <div className="flex flex-wrap gap-2">
        <Button variant="secondary" loading={action.pending} onClick={test}>
          {declared ? 'Vérifier la déclaration' : 'Tester la connexion'}
        </Button>
        {editable && !editing && (
          <Button variant="secondary" onClick={edit}>
            Modifier
          </Button>
        )}
        <Button variant="secondary" onClick={toggle}>
          {connector.enabled ? 'Désactiver' : 'Activer'}
        </Button>
        {added && (
          <Button variant="danger" onClick={remove}>
            Supprimer
          </Button>
        )}
      </div>
      {editing &&
        (rest ? (
          <RestForm data={data} connector={connector} onDone={done} />
        ) : microsoft365 ? (
          <Microsoft365Form connector={connector} onDone={done} />
        ) : google ? (
          <GoogleWorkspaceForm connector={connector} onDone={done} />
        ) : mail ? (
          <MailServerForm connector={connector} onDone={done} />
        ) : (
          <McpForm data={data} connector={connector} onDone={done} />
        ))}
      {tested && !tested.ok && (
        <ErrorNote message={`Échec : ${tested.error ?? 'erreur inconnue'}`} />
      )}
      {tested?.ok && (
        <section className="flex flex-col gap-2">
          <p className="text-sm text-ok">
            {isRest
              ? `Déclaration vérifiée : ${tested.tools.length} outil(s). L’API n’est pas appelée ; le premier appel d’une demande dira si elle répond.`
              : isMicrosoft365 || isGoogle
                ? `Déclaration vérifiée : ${tested.tools.length} outil(s). ${isGoogle ? 'Google' : 'Microsoft'} n’est pas appelé : chaque collaborateur relie son compte dans « Mon compte ».`
                : isMail
                  ? `Déclaration vérifiée : ${tested.tools.length} outil(s). Les serveurs de messagerie ne sont pas joints : chaque collaborateur relie son compte dans « Mon compte ».`
                  : `Connexion réussie : ${tested.tools.length} outil(s) exposé(s).`}
          </p>
          {added && tested.tools.length > 0 && (
            <ToolPolicies
              // Each test brings the server's tools and their current rules: the
              // form starts again from them, never from a former test.
              key={tests}
              connectorId={connector.id}
              data={data}
              tools={tested.tools}
              // A REST operation's description is changed in its declaration.
              replaceableDescriptions={Boolean(connector.mcp)}
              onSaved={() => {
                setTested(null);
                onChanged();
              }}
            />
          )}
        </section>
      )}
    </Card>
  );
}
