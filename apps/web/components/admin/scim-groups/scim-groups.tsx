'use client';

import { Card, Help, ListCut, Loaded } from '@/components/ui';
import { useApiData, type OrgUnitView, type Roles, type ScimGroups as GroupList } from '@/lib/api';
import { GroupCard } from './group-card';

/**
 * The groups the company's identity provider sends through SCIM (ADR-258)
 * and the roles they give their members (ADR-259), for who grants roles on
 * the whole company (`role:manage`): each group with its roles, how many of
 * its members hold each, and its members on demand (ADR-260). `onChanged`
 * reads again the accounts, whose habilitations a group changes.
 */
export function ScimGroups({ units, onChanged }: { units: OrgUnitView[]; onChanged: () => void }) {
  const groups = useApiData<GroupList>('/admin/scim/groups');
  const roles = useApiData<Roles>('/admin/roles');

  function changed() {
    groups.reload();
    onChanged();
  }

  return (
    <Card className="flex flex-col gap-3 p-4">
      <h2 className="font-medium">Groupes du fournisseur d’identité</h2>
      <p className="text-sm text-muted">
        Le fournisseur d’identité envoie aussi ses groupes. Associez un groupe à un rôle : chacun de
        ses membres le reçoit tant qu’il en fait partie.
      </p>
      <Help>
        <p>
          Un rôle d’administration ne s’associe que sur toute l’entreprise, et seulement si vous
          détenez vous-même ses permissions d’administration sur toute l’entreprise.
        </p>
        <p>
          Un membre ne reçoit un rôle que si le jeton qui l’a mis dans le groupe a été créé par un
          compte qui pouvait le lui faire donner. Sinon il reste membre, sans ce rôle.
        </p>
        <p>
          Retirer une association retire le rôle à tous ceux qui le tenaient par le groupe. Un rôle
          qu’un groupe donne ne se retire pas d’un compte seul.
        </p>
      </Help>
      <Loaded state={groups}>
        {(data) => (
          <Loaded state={roles}>
            {(known) => (
              <>
                {data.cutAt !== null && (
                  <ListCut>Seuls les {data.cutAt} groupes les plus récents sont montrés.</ListCut>
                )}
                {data.groups.length === 0 ? (
                  <p className="text-sm text-muted">
                    Aucun groupe : le fournisseur d’identité n’en a envoyé aucun.
                  </p>
                ) : (
                  <ul className="flex flex-col gap-3">
                    {data.groups.map((group) => (
                      <GroupCard
                        key={group.id}
                        group={group}
                        roles={known.roles}
                        units={units}
                        onChanged={changed}
                      />
                    ))}
                  </ul>
                )}
              </>
            )}
          </Loaded>
        )}
      </Loaded>
    </Card>
  );
}
