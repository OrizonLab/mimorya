-- What the company consumed is either a model call or an embedding
-- (issue #304): the `tool` kind was never recorded, so no row holds it,
-- and the usage screen no longer lists it.
ALTER TABLE usage_records DROP CONSTRAINT usage_records_kind_check;
ALTER TABLE usage_records
  ADD CONSTRAINT usage_records_kind_check CHECK (kind IN ('llm', 'embedding'));
