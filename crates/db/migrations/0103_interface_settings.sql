-- How each person's interface opens (ADR-231): the administration in its
-- simple view, or its advanced one. Without a row, the simple view. Read
-- with the person's own profile, written by the person alone; exported with
-- their data and deleted with their account.
CREATE TABLE user_interface_settings (
  tenant_id uuid NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
  user_id uuid NOT NULL,
  advanced_administration boolean NOT NULL DEFAULT false,
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, user_id),
  CONSTRAINT user_interface_settings_user_id_fkey FOREIGN KEY (tenant_id, user_id)
    REFERENCES users (tenant_id, id) ON DELETE CASCADE
);

ALTER TABLE user_interface_settings ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON user_interface_settings AS PERMISSIVE FOR ALL TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE, DELETE ON user_interface_settings TO mimorya_app;
