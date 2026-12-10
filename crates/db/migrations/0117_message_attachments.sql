-- The files a person joins to a message of their conversation (ADR-262):
-- documents of the kinds a company deposits, their text read at once by
-- the extraction process (`text_content`, `text_chars`), and photos or
-- images, kept as joined and given to the model as they are, their width
-- and height read from their header. A file is joined first, unsent
-- (`message_id` null), then sent with the message that names it, at its
-- place among that message's files. It is its owner's alone, and goes
-- with their message (by the retention, which deletes messages, ADR-256,
-- or their conversations, ADR-186), with their account (ADR-189), or with
-- their company. One joined and never sent goes after a day
-- (`system_purge_unsent_attachments`, run by the retention pass). What an
-- active detection of instructions meant for an AI decided of a document
-- (ADR-213, D6), once a run gave it to the model, is kept (`screened`):
-- never asked again, each later run given it held as it says.
CREATE TABLE message_attachments (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id uuid NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
  owner_user_id uuid NOT NULL,
  message_id uuid,
  position smallint CHECK (position BETWEEN 0 AND 4),
  file_name text NOT NULL CHECK (char_length(file_name) BETWEEN 1 AND 255),
  kind text NOT NULL CHECK (kind IN ('pdf', 'docx', 'markdown', 'text',
                                     'png', 'jpeg', 'gif', 'webp')),
  byte_size integer NOT NULL CHECK (byte_size BETWEEN 1 AND 10485760),
  page_count integer CHECK (page_count >= 1),
  image_width integer CHECK (image_width BETWEEN 1 AND 8000),
  image_height integer CHECK (image_height BETWEEN 1 AND 8000),
  text_content text,
  text_chars integer CHECK (text_chars >= 0),
  screened text CHECK (screened IN ('clear', 'suspect')),
  content bytea NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT message_attachments_tenant_id_id_key UNIQUE (tenant_id, id),
  CONSTRAINT message_attachments_place_key UNIQUE (tenant_id, message_id, position),
  CONSTRAINT message_attachments_owner_fkey FOREIGN KEY (tenant_id, owner_user_id)
    REFERENCES users (tenant_id, id) ON DELETE CASCADE,
  CONSTRAINT message_attachments_message_fkey FOREIGN KEY (tenant_id, message_id)
    REFERENCES messages (tenant_id, id) ON DELETE CASCADE,
  -- Sent, it has its place among its message's files; unsent, none.
  CONSTRAINT message_attachments_placed CHECK ((message_id IS NULL) = (position IS NULL)),
  -- A document has its text, an image its size, never the other; an image
  -- is never screened.
  CONSTRAINT message_attachments_read CHECK (
    CASE WHEN kind IN ('png', 'jpeg', 'gif', 'webp')
      THEN text_content IS NULL AND text_chars IS NULL AND page_count IS NULL
           AND screened IS NULL
           AND image_width IS NOT NULL AND image_height IS NOT NULL
      ELSE text_content IS NOT NULL AND text_chars IS NOT NULL
           AND image_width IS NULL AND image_height IS NULL
    END)
);

-- Kept as joined: an image or a PDF is compressed already.
ALTER TABLE message_attachments ALTER COLUMN content SET STORAGE EXTERNAL;

-- A message's files; a person's, their unsent ones counted at each new one
-- and all of them found when their account is erased; the unsent ones the
-- retention deletes, found without reading the others.
CREATE INDEX message_attachments_message ON message_attachments (tenant_id, message_id)
  WHERE message_id IS NOT NULL;
CREATE INDEX message_attachments_owner ON message_attachments (tenant_id, owner_user_id);
CREATE INDEX message_attachments_unsent_since ON message_attachments (created_at)
  WHERE message_id IS NULL;

ALTER TABLE message_attachments ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON message_attachments AS PERMISSIVE FOR ALL
  TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

-- Joined, sent with a message (its place, nothing else), screened once,
-- withdrawn unsent.
GRANT SELECT, INSERT, DELETE ON message_attachments TO mimorya_app;
GRANT UPDATE (message_id, position, screened) ON message_attachments TO mimorya_app;

-- The files joined more than a day ago and never sent, in every company:
-- how many went.
CREATE FUNCTION system_purge_unsent_attachments()
RETURNS integer
LANGUAGE sql
VOLATILE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  WITH deleted AS (
    DELETE FROM message_attachments
     WHERE message_id IS NULL
       AND created_at < now() - interval '24 hours'
    RETURNING 1
  )
  SELECT count(*)::integer FROM deleted
$$;

REVOKE ALL ON FUNCTION system_purge_unsent_attachments() FROM PUBLIC;

GRANT EXECUTE ON FUNCTION system_purge_unsent_attachments() TO mimorya_app;
