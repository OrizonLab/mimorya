'use client';

import { useState, type FormEvent } from 'react';
import { Button, ErrorNote, Field, Select } from '@/components/ui';
import {
  api,
  useAction,
  type Created,
  type GroupRoleGrant,
  type OrgUnitView,
  type RoleView,
} from '@/lib/api';
import { ScopeFields, scopeBody, type ScopeChoice } from '../users/scope-fields';

/**
 * Makes a group give a role on a scope to each of its members (ADR-259,
 * ADR-260). The rules are the server's: its refusal is said as it comes.
 */
export function GroupRoleForm({
  groupId,
  groupName,
  roles,
  units,
  onGiven,
}: {
  groupId: string;
  groupName: string;
  roles: RoleView[];
  units: OrgUnitView[];
  onGiven: () => void;
}) {
  const [roleId, setRoleId] = useState(roles[0]?.id ?? '');
  const [scope, setScope] = useState<ScopeChoice>('tenant');
  const [orgUnitId, setOrgUnitId] = useState(units[0]?.id ?? '');
  const action = useAction();

  async function submit(event: FormEvent) {
    event.preventDefault();
    const given = await action.run(() =>
      api.post<Created>(`/admin/scim/groups/${groupId}/roles`, {
        roleId,
        scope: scopeBody(scope, orgUnitId),
      } satisfies GroupRoleGrant),
    );
    if (given) onGiven();
  }

  return (
    <form
      onSubmit={submit}
      aria-label={`Associer un rôle au groupe ${groupName}`}
      className="flex flex-col gap-3 rounded-lg bg-surface-2 p-3"
    >
      <div className="grid gap-3 sm:grid-cols-3">
        <Field label="Rôle">
          <Select value={roleId} onChange={(e) => setRoleId(e.target.value)}>
            {roles.map((r) => (
              <option key={r.id} value={r.id}>
                {r.name}
              </option>
            ))}
          </Select>
        </Field>
        <ScopeFields
          scope={scope}
          onScope={setScope}
          orgUnitId={orgUnitId}
          onOrgUnit={setOrgUnitId}
          units={units}
        />
      </div>
      {action.error && <ErrorNote message={action.error} />}
      <Button type="submit" className="w-fit" loading={action.pending}>
        Associer le rôle
      </Button>
    </form>
  );
}
