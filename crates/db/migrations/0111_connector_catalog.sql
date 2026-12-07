-- MCP servers a company adds from the catalogue of connectors (ADR-248): the
-- application of the catalogue each came from, which the catalogue says is
-- added already. One connector per application and company; one added by
-- hand has none. It says nothing of a person.
ALTER TABLE connector_instances ADD COLUMN catalog_key text
  CONSTRAINT connector_instances_catalog_key_check
  CHECK (catalog_key ~ '^[a-z0-9]+(-[a-z0-9]+)*$');

CREATE UNIQUE INDEX connector_instances_one_per_catalog_key
  ON connector_instances (tenant_id, catalog_key) WHERE catalog_key IS NOT NULL;
