-- The operator's record as processor (RGPD art. 30, 2, ADR-244): for each
-- company it processes data for, the controller's name and contact details,
-- with its representative and its data protection officer, as the contract
-- between them gives them. Written by the operator from its command line
-- (`mimorya-admin set-company-contact`), in the company's own transaction,
-- audited without the values; read when the operator draws its register.
-- Deleted with the company, or by `clear-company-contact`. No route of the
-- application reads or writes it.
CREATE TABLE controller_contacts (
  tenant_id uuid PRIMARY KEY REFERENCES tenants(id) ON DELETE CASCADE,
  legal_name text NOT NULL CHECK (char_length(legal_name) BETWEEN 1 AND 200),
  address text NOT NULL CHECK (char_length(address) BETWEEN 1 AND 300),
  contact text NOT NULL CHECK (char_length(contact) BETWEEN 1 AND 200),
  representative text CHECK (char_length(representative) BETWEEN 1 AND 300),
  protection_officer text CHECK (char_length(protection_officer) BETWEEN 1 AND 300),
  updated_at timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE controller_contacts ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON controller_contacts AS PERMISSIVE FOR ALL TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE, DELETE ON controller_contacts TO mimorya_app;

-- Every company of the platform, by its identifier alone, for the
-- operator's register: each is then read in its own transaction, under its
-- row-level security.
CREATE FUNCTION system_companies()
RETURNS TABLE (tenant_id uuid)
LANGUAGE sql
STABLE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  SELECT tenants.id FROM tenants ORDER BY tenants.slug
$$;

REVOKE ALL ON FUNCTION system_companies() FROM PUBLIC;

GRANT EXECUTE ON FUNCTION system_companies() TO mimorya_app;
