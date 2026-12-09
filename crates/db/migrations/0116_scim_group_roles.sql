-- A group the identity provider sends through SCIM (ADR-258), associated by
-- an administrator with a role on a scope (ADR-259): its members hold the
-- role while they are in the group. What each member holds is a row of
-- role_assignments, made for each member and each association, and gone
-- with the member's place in the group, the association, the group, the
-- role or the unit: the authorization engine, the administrators found by
-- permission and every other reader of role_assignments see it without
-- knowing of groups.
CREATE TABLE scim_group_roles (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id uuid NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
  group_id uuid NOT NULL,
  role_id uuid NOT NULL,
  scope_type text NOT NULL CHECK (scope_type IN ('tenant', 'org_unit', 'self')),
  scope_org_unit_id uuid,
  include_descendants boolean NOT NULL DEFAULT true,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT scim_group_roles_scope_unit_check
    CHECK ((scope_type = 'org_unit') = (scope_org_unit_id IS NOT NULL)),
  -- What the assignments made from it name.
  CONSTRAINT scim_group_roles_group_key UNIQUE (tenant_id, id, group_id),
  -- A group holds a role on a scope once.
  CONSTRAINT scim_group_roles_once UNIQUE NULLS NOT DISTINCT
    (tenant_id, group_id, role_id, scope_type, scope_org_unit_id, include_descendants),
  CONSTRAINT scim_group_roles_group_fkey FOREIGN KEY (tenant_id, group_id)
    REFERENCES scim_groups (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT scim_group_roles_role_fkey FOREIGN KEY (tenant_id, role_id)
    REFERENCES roles (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT scim_group_roles_unit_fkey FOREIGN KEY (tenant_id, scope_org_unit_id)
    REFERENCES org_units (tenant_id, id) ON DELETE CASCADE
);

-- A role's and a unit's associations, counted before either is changed
-- or deleted.
CREATE INDEX scim_group_roles_role ON scim_group_roles (tenant_id, role_id);
CREATE INDEX scim_group_roles_unit ON scim_group_roles (tenant_id, scope_org_unit_id)
  WHERE scope_org_unit_id IS NOT NULL;

ALTER TABLE scim_group_roles ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON scim_group_roles AS PERMISSIVE FOR ALL
  TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, DELETE ON scim_group_roles TO mimorya_app;

-- An assignment a group gives names the association and the member's place
-- in the group, both or neither; leaving the group, or the association
-- gone, takes it away.
ALTER TABLE role_assignments
  ADD COLUMN scim_group_id uuid,
  ADD COLUMN scim_group_role_id uuid,
  ADD CONSTRAINT role_assignments_scim_group_check
    CHECK ((scim_group_id IS NULL) = (scim_group_role_id IS NULL)),
  ADD CONSTRAINT role_assignments_scim_group_role_fkey
    FOREIGN KEY (tenant_id, scim_group_role_id, scim_group_id)
    REFERENCES scim_group_roles (tenant_id, id, group_id) ON DELETE CASCADE,
  ADD CONSTRAINT role_assignments_scim_group_member_fkey
    FOREIGN KEY (tenant_id, scim_group_id, user_id)
    REFERENCES scim_group_members (tenant_id, group_id, user_id) ON DELETE CASCADE;

-- One assignment per association and member; found when either goes.
CREATE UNIQUE INDEX role_assignments_scim_group_role
  ON role_assignments (tenant_id, scim_group_role_id, user_id)
  WHERE scim_group_role_id IS NOT NULL;
CREATE INDEX role_assignments_scim_group_member
  ON role_assignments (tenant_id, scim_group_id, user_id)
  WHERE scim_group_id IS NOT NULL;

-- Who put each member in its group: the account that made the SCIM token
-- which added it. An association gives its role only to the members a
-- token put there with the power of its maker; unknown for a member
-- received before, emptied when that account is erased.
ALTER TABLE scim_group_members
  ADD COLUMN added_by uuid,
  ADD CONSTRAINT scim_group_members_added_by_fkey FOREIGN KEY (tenant_id, added_by)
    REFERENCES users (tenant_id, id) ON DELETE SET NULL (added_by);

-- The members an account's tokens added, found when it is erased.
CREATE INDEX scim_group_members_added_by ON scim_group_members (tenant_id, added_by)
  WHERE added_by IS NOT NULL;
