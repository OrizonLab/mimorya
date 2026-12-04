-- The monthly report of the « Bilan » (ADR-247): on the first working day
-- of each month, the four figures of the month just ended, compared with
-- the month before, are e-mailed to each person who holds `value:read` on
-- the whole company and asked for them in « Mon compte ».
--
-- Asking for it is one more choice among the e-mails a person receives
-- (ADR-094), off unless asked for.
ALTER TABLE user_notification_settings
  ADD COLUMN monthly_report boolean NOT NULL DEFAULT false;

-- The last month whose report left for each company, by its first day:
-- once a month, whichever process runs the pass. Nothing of a person.
CREATE TABLE tenant_value_report_mailings (
  tenant_id uuid PRIMARY KEY REFERENCES tenants(id) ON DELETE CASCADE,
  month date NOT NULL
    CONSTRAINT tenant_value_report_mailings_month CHECK (extract(day FROM month) = 1),
  sent_at timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE tenant_value_report_mailings ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON tenant_value_report_mailings AS PERMISSIVE FOR ALL TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE ON tenant_value_report_mailings TO mimorya_app;

-- The active companies whose report of `reported` has not left, among those
-- that existed before `ended`, the end of that month: the pass then reads
-- each in its own company.
CREATE FUNCTION system_value_reports_due(reported date, ended timestamptz)
RETURNS TABLE (tenant_id uuid)
LANGUAGE sql
STABLE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  SELECT tenants.id
    FROM tenants
   WHERE tenants.status = 'active'
     AND tenants.created_at < ended
     AND NOT EXISTS (
       SELECT 1 FROM tenant_value_report_mailings
        WHERE tenant_value_report_mailings.tenant_id = tenants.id
          AND tenant_value_report_mailings.month >= reported
     )
   ORDER BY tenants.slug
$$;

REVOKE ALL ON FUNCTION system_value_reports_due(date, timestamptz) FROM PUBLIC;

GRANT EXECUTE ON FUNCTION system_value_reports_due(date, timestamptz) TO mimorya_app;
