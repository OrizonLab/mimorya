'use client';

import { Badge, Cell, DataTable, LabelBadge, ListCut, Loaded } from '@/components/ui';
import { useApiData, type GroupRoleView, type ScimGroupMembers } from '@/lib/api';
import { ACCOUNT_STATUS } from '@/lib/labels';

/**
 * The members most recently put in a group, and for each the roles it
 * holds through the group and those it was left out of (ADR-260): read
 * only once the group is opened, again when its roles change (the caller
 * keys it by them).
 */
export function GroupMembers({ groupId, roles }: { groupId: string; roles: GroupRoleView[] }) {
  const state = useApiData<ScimGroupMembers>(`/admin/scim/groups/${groupId}/members`);
  return (
    <Loaded state={state}>
      {(data) => (
        <div className="flex flex-col gap-2">
          {data.cutAt !== null && (
            <ListCut>Seuls les {data.cutAt} derniers membres ajoutés sont montrés.</ListCut>
          )}
          <DataTable columns={['Membre', 'Rôles reçus par le groupe']}>
            {data.members.map((member) => {
              const held = roles.filter((r) => member.roles.includes(r.id));
              const missing = roles.filter((r) => !member.roles.includes(r.id));
              return (
                <tr key={member.id} className="align-top">
                  <Cell>
                    <p className="font-medium">{member.displayName}</p>
                    <p className="text-xs text-muted">{member.email}</p>
                    {member.status !== 'active' && (
                      <LabelBadge labels={ACCOUNT_STATUS} value={member.status} />
                    )}
                  </Cell>
                  <Cell>
                    <ul className="flex flex-wrap gap-1">
                      {held.map((r) => (
                        <li key={r.id}>
                          <Badge tone="ok">{r.label}</Badge>
                        </li>
                      ))}
                      {missing.map((r) => (
                        <li key={r.id}>
                          <Badge tone="warn">Ne reçoit pas : {r.label}</Badge>
                        </li>
                      ))}
                      {roles.length === 0 && (
                        <li className="text-xs text-muted">Le groupe ne donne aucun rôle.</li>
                      )}
                    </ul>
                  </Cell>
                </tr>
              );
            })}
            {data.members.length === 0 && (
              <tr>
                <Cell colSpan={2} className="py-4 text-center text-muted">
                  Le groupe n’a aucun membre.
                </Cell>
              </tr>
            )}
          </DataTable>
        </div>
      )}
    </Loaded>
  );
}
