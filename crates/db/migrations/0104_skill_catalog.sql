-- Skills a company adds from the platform's catalogue (ADR-233): the pack a
-- skill came from, and the catalogue's version each of its versions was
-- written from, against which a newer one of the catalogue is told apart.
-- A skill written by hand has neither. Neither says anything of a person.
ALTER TABLE skills ADD COLUMN catalog_pack text
  CONSTRAINT skills_catalog_pack_check CHECK (catalog_pack ~ '^[a-z0-9]+(-[a-z0-9]+)*$');

ALTER TABLE skill_versions ADD COLUMN catalog_version integer
  CONSTRAINT skill_versions_catalog_version_check CHECK (catalog_version > 0);
