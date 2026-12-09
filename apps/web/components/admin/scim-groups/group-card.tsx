'use client';

import { useState } from 'react';
import { Badge, Button, ErrorNote } from '@/components/ui';
import {
  api,
  useAction,
  type Done,
  type OrgUnitView,
  type RoleView,
  type ScimGroupView,
} from '@/lib/api';
import { GroupMembers } from './group-members';
import { GroupRoleForm } from './group-role-form';

/**
 * A group the identity provider sent (ADR-258): the roles it gives, how
 * many of its members hold each, their withdrawal and a new one, and its
 * members on demand (ADR-259, ADR-260). A group the reader is in is only
 * read: another administrator sets its roles, as the server requires.
 */
export function GroupCard({
  group,
  roles,
  units,
  onChanged,
}: {
  group: ScimGroupView;
  roles: RoleView[];
  units: OrgUnitView[];
  onChanged: () => void;
}) {
  const [open, setOpen] = useState(false);
  const withdraw = useAction();

  async function remove(id: string, label: string, holders: number) {
    const asked = `Ne plus donner « ${label} » aux membres du groupe « ${group.name} » ? ${holders} personne(s) perdent ce rôle.`;
    if (!window.confirm(asked)) return;
    if (await withdraw.run(() => api.delete<Done>(`/admin/scim/group-roles/${id}`))) onChanged();
  }

  return (
    <li className="flex flex-col gap-3 rounded-lg border border-line p-3">
      <div className="flex flex-wrap items-center gap-2">
        <p className="font-medium">{group.name}</p>
        <span className="text-xs text-muted">{group.members} membre(s)</span>
        {group.includesYou && <Badge>Vous en êtes membre</Badge>}
      </div>
      {group.roles.length === 0 ? (
        <p className="text-sm text-muted">Ce groupe ne donne aucun rôle.</p>
      ) : (
        <ul className="flex flex-col gap-1">
          {group.roles.map((r) => (
            <li key={r.id} className="flex flex-wrap items-center gap-2 text-sm">
              <span className="flex-1">
                {r.label}
                <span className="text-xs text-muted">
                  {' '}
                  — reçu par {r.holders} membre(s) sur {group.members}
                </span>
              </span>
              {!group.includesYou && (
                <Button
                  variant="secondary"
                  aria-label={`Ne plus donner ${r.label} au groupe ${group.name}`}
                  onClick={() => remove(r.id, r.label, r.holders)}
                  loading={withdraw.pending}
                >
                  Retirer
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
      {withdraw.error && <ErrorNote message={withdraw.error} />}
      {group.includesYou ? (
        <p className="text-xs text-muted">
          Vous êtes membre de ce groupe : un autre administrateur règle ses rôles.
        </p>
      ) : (
        <GroupRoleForm
          groupId={group.id}
          groupName={group.name}
          roles={roles}
          units={units}
          onGiven={onChanged}
        />
      )}
      <Button variant="ghost" className="w-fit" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? 'Masquer les membres' : 'Voir les membres'}
      </Button>
      {open && (
        <GroupMembers
          key={group.roles.map((r) => `${r.id}:${r.holders}`).join(',')}
          groupId={group.id}
          roles={group.roles}
        />
      )}
    </li>
  );
}
