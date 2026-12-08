-- The groups a company's identity provider sends through SCIM (ADR-258),
-- and their members: accounts of the company. A group's name is its own in
-- the company, compared without case, as the provider looks one up
-- (`displayName eq "…"`); the provider's identifier of it (`externalId`),
-- when it gives one, too. Gone with the company; a member gone with its
-- account, or with the group.
CREATE TABLE scim_groups (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id uuid NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
  display_name citext NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 256),
  external_id text CHECK (char_length(external_id) BETWEEN 1 AND 255),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT scim_groups_tenant_id_id_key UNIQUE (tenant_id, id),
  CONSTRAINT scim_groups_display_name_key UNIQUE (tenant_id, display_name),
  CONSTRAINT scim_groups_external_id_key UNIQUE (tenant_id, external_id)
);

ALTER TABLE scim_groups ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON scim_groups AS PERMISSIVE FOR ALL
  TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE, DELETE ON scim_groups TO mimorya_app;

CREATE TABLE scim_group_members (
  tenant_id uuid NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
  group_id uuid NOT NULL,
  user_id uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, group_id, user_id),
  CONSTRAINT scim_group_members_group_fkey FOREIGN KEY (tenant_id, group_id)
    REFERENCES scim_groups (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT scim_group_members_user_fkey FOREIGN KEY (tenant_id, user_id)
    REFERENCES users (tenant_id, id) ON DELETE CASCADE
);

-- An account's groups, and its erasure, found without reading every
-- member of the company.
CREATE INDEX scim_group_members_user ON scim_group_members (tenant_id, user_id);

ALTER TABLE scim_group_members ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON scim_group_members AS PERMISSIVE FOR ALL
  TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, DELETE ON scim_group_members TO mimorya_app;
