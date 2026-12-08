'use client';

import { useState } from 'react';
import { Button, Checkbox, ErrorNote, Select, Textarea } from '@/components/ui';
import {
  api,
  useAction,
  type ConnectorUpdate,
  type Connectors,
  type TestedTool,
  type ToolPolicyChange,
  type ToolRisk,
} from '@/lib/api';
import { RISK_LABELS } from '@/lib/labels';

const ALWAYS = 'connector:use';

/** The longest description a server may declare, or an administrator write. */
const MAX_DESCRIPTION = 1000;

/** What the server of an application declares, for each risk it proposes (ADR-250). */
const DECLARED: Partial<Record<ToolRisk, string>> = {
  read: 'le serveur déclare que cet outil ne fait que lire',
  write: 'le serveur déclare que cet outil ajoute sans rien supprimer',
  irreversible: 'le serveur déclare que cet outil peut supprimer ou écraser des données',
};

/**
 * Maps each tool of a server or REST API to a risk and the permissions it
 * requires, and may replace what the model reads of an MCP server's tool
 * (ADR-057; a REST operation's is written in its declaration, ADR-112).
 * For an application of the catalogue, the risk its server declares of a
 * tool is proposed: taken into the form in one click, applied only once
 * saved (ADR-250).
 */
export function ToolPolicies({
  connectorId,
  data,
  tools,
  replaceableDescriptions,
  onSaved,
}: {
  connectorId: string;
  data: Connectors;
  tools: TestedTool[];
  replaceableDescriptions: boolean;
  onSaved: () => void;
}) {
  const [policies, setPolicies] = useState(() =>
    Object.fromEntries(tools.map((t) => [t.name, { ...t }])),
  );
  const action = useAction();
  const choices = data.permissions.filter((p) => p.permission !== ALWAYS);
  const proposed = Object.values(policies).filter(
    (t) => t.proposedRisk !== null && t.proposedRisk !== t.risk,
  );
  // Risks run from harmless to irreversible: one taken lower asks for
  // fewer validations, which the administrator is told before taking it.
  const rank = (risk: ToolRisk) => data.risks.indexOf(risk);
  const lowered = proposed.filter((t) => t.proposedRisk && rank(t.proposedRisk) < rank(t.risk));

  function adoptProposals() {
    setPolicies((current) =>
      Object.fromEntries(
        Object.entries(current).map(([name, p]) => [
          name,
          { ...p, risk: p.proposedRisk ?? p.risk },
        ]),
      ),
    );
  }

  function change(name: string, patch: Partial<TestedTool>) {
    setPolicies((current) => ({ ...current, [name]: { ...current[name]!, ...patch } }));
  }

  function toggle(name: string, permission: string) {
    const held = policies[name]!.permissions;
    change(name, {
      permissions: held.includes(permission)
        ? held.filter((p) => p !== permission)
        : [...held, permission],
    });
  }

  async function save() {
    const toolPolicies = Object.fromEntries(
      Object.values(policies).map((p) => [
        p.name,
        {
          enabled: p.enabled,
          risk: p.risk,
          permissions: p.permissions.filter((x) => x !== ALWAYS),
          // Blank: the server's own.
          description: replaceableDescriptions
            ? p.replacedDescription?.trim() || undefined
            : undefined,
        } satisfies ToolPolicyChange,
      ]),
    );
    const update = { toolPolicies } satisfies ConnectorUpdate;
    if (await action.run(() => api.patch(`/admin/connectors/${connectorId}`, update))) {
      onSaved();
    }
  }

  return (
    <div className="flex flex-col gap-3">
      {proposed.length > 0 && (
        <div className="flex flex-col gap-2 rounded-lg border border-line p-3 text-sm">
          <p>
            Le serveur de l’application déclare ce que font certains de ses outils : un autre risque
            que celui choisi est proposé pour {proposed.length} outil(s)
            {lowered.length > 0 && `, dont ${lowered.length} moins strict(s)`}. Il ne s’applique
            qu’une fois les règles enregistrées.
          </p>
          <Button variant="secondary" className="w-fit" onClick={adoptProposals}>
            Reprendre les risques proposés
          </Button>
        </div>
      )}
      {Object.values(policies).map((tool) => (
        <div key={tool.name} className="flex flex-col gap-2 rounded-lg bg-surface-2 p-3 text-sm">
          <label className="flex items-start gap-2">
            <Checkbox
              className="mt-0.5"
              checked={tool.enabled}
              onChange={(e) => change(tool.name, { enabled: e.target.checked })}
            />
            <span>
              <span className="font-medium">{tool.title}</span>{' '}
              <code className="text-xs text-muted">{tool.name}</code>
              <span className="block text-xs text-muted">{tool.description}</span>
            </span>
          </label>
          <div className="grid gap-2 sm:grid-cols-[12rem_1fr]">
            <div className="flex flex-col gap-1 self-start">
              <Select
                aria-label={`Risque de ${tool.name}`}
                aria-describedby={
                  tool.proposedRisk && tool.proposedRisk !== tool.risk
                    ? `proposal-${tool.name}`
                    : undefined
                }
                value={tool.risk}
                onChange={(e) => change(tool.name, { risk: e.target.value as ToolRisk })}
              >
                {data.risks.map((risk) => (
                  <option key={risk} value={risk}>
                    {RISK_LABELS[risk]?.label ?? risk}
                  </option>
                ))}
              </Select>
              {tool.proposedRisk && tool.proposedRisk !== tool.risk && (
                <span id={`proposal-${tool.name}`} className="text-xs text-muted">
                  Proposé : « {RISK_LABELS[tool.proposedRisk]?.label ?? tool.proposedRisk} »,{' '}
                  {DECLARED[tool.proposedRisk] ?? 'd’après ce que déclare le serveur'}.
                </span>
              )}
            </div>
            <fieldset className="flex flex-wrap gap-x-4 gap-y-1">
              <legend className="sr-only">Permissions requises pour {tool.name}</legend>
              <label className="flex items-center gap-1 text-muted">
                <Checkbox checked disabled /> Utiliser les connecteurs
              </label>
              {choices.map((p) => (
                <label key={p.permission} className="flex items-center gap-1">
                  <Checkbox
                    checked={tool.permissions.includes(p.permission)}
                    onChange={() => toggle(tool.name, p.permission)}
                  />
                  {p.label}
                </label>
              ))}
            </fieldset>
          </div>
          {replaceableDescriptions && (
            <label className="flex flex-col gap-1 text-xs text-muted">
              Description lue par l’assistant (vide : celle du serveur)
              <Textarea
                aria-label={`Description de ${tool.name} lue par l’assistant`}
                rows={2}
                maxLength={MAX_DESCRIPTION}
                placeholder={tool.description}
                value={tool.replacedDescription ?? ''}
                onChange={(e) => change(tool.name, { replacedDescription: e.target.value })}
              />
            </label>
          )}
        </div>
      ))}
      <p className="text-xs text-muted">
        Un outil non associé demande une validation humaine (risque « Modification ») et la seule
        permission d’utiliser les connecteurs. Les risques « Lecture » et « Brouillon » s’exécutent
        sans validation selon le niveau d’autonomie de l’entreprise.{' '}
        {replaceableDescriptions
          ? 'Une description remplacée est ce que lit le modèle pour choisir l’outil, toujours précédée du nom du serveur : elle ne change ni son risque ni ses permissions.'
          : 'La description d’une opération se change dans sa déclaration (« Modifier »).'}
      </p>
      {action.error && <ErrorNote message={action.error} />}
      <Button className="w-fit" loading={action.pending} onClick={save}>
        Enregistrer les règles des outils
      </Button>
    </div>
  );
}
