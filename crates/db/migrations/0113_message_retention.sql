-- A conversation still active loses, message by message, what is older
-- than its company's conversations duration (ADR-256): its messages, its
-- requests ended before then (with their events, tool calls, approvals and
-- sub-agents' runs), its missions ended before then, and the text of its
-- summary once that text reflects a message gone. The idle conversations
-- still go whole (ADR-186); the two purges never take the same one.

-- A summary's text may be erased while its place is kept: the next fold
-- starts again from the message after it, and the text then reflects the
-- messages from the first it folds (`reflects_since`). No text, no
-- reflection, nothing folded; a text reflects at least one message.
ALTER TABLE conversation_summaries ALTER COLUMN content DROP NOT NULL;
ALTER TABLE conversation_summaries ADD COLUMN reflects_since timestamptz;
-- The texts written so far reflect their conversation from its first
-- message.
UPDATE conversation_summaries s
   SET reflects_since = coalesce(
     (SELECT min(m.created_at) FROM messages m
       WHERE m.tenant_id = s.tenant_id AND m.conversation_id = s.conversation_id),
     s.updated_at);
ALTER TABLE conversation_summaries DROP CONSTRAINT conversation_summaries_folded;
ALTER TABLE conversation_summaries
  ADD CONSTRAINT conversation_summaries_folded CHECK (folded_messages >= 0),
  ADD CONSTRAINT conversation_summaries_reflected CHECK (
    (content IS NULL) = (reflects_since IS NULL)
    AND (content IS NULL) = (folded_messages = 0));

-- The horizon before which a conversation's messages were last deleted:
-- what its owner is told. Written by the purge alone, which leaves
-- `updated_at` as it was.
ALTER TABLE conversations ADD COLUMN messages_purged_before timestamptz;

-- What the conversations still active hold from before their company's
-- horizon (ADR-256), `p_batch` conversations at most (the database keeps
-- it from 1 to 500), the least recently active first: one a run still
-- lives in is left, as one a turn holds; audited
-- (`conversation.messages_purged`, the counts alone).
CREATE FUNCTION system_purge_old_messages(p_batch integer)
RETURNS TABLE (tenant_id uuid, conversations integer, messages integer, runs integer,
               missions integer)
LANGUAGE sql
VOLATILE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  WITH horizons AS (
    SELECT h.tenant_id, h.conversations_before FROM retention_horizons() h
  ),
  -- Each company's active conversations, through its own index, that hold
  -- something from before its horizon; then the least recently active of
  -- them all, a batch at most, unlocked. An idle one is the other purge's.
  candidates AS (
    SELECT picked.tenant_id, picked.id
      FROM horizons h
      CROSS JOIN LATERAL (
        SELECT c.tenant_id, c.id, c.updated_at
          FROM conversations c
         WHERE c.tenant_id = h.tenant_id
           AND c.updated_at >= h.conversations_before
           -- One begun since holds nothing from before.
           AND c.created_at < h.conversations_before
           AND (EXISTS (
                  SELECT 1 FROM messages m
                   WHERE m.conversation_id = c.id
                     AND m.tenant_id = c.tenant_id
                     AND m.created_at < h.conversations_before)
                OR EXISTS (
                  SELECT 1 FROM agent_runs r
                   WHERE r.conversation_id = c.id
                     AND r.tenant_id = c.tenant_id
                     AND r.created_at < h.conversations_before
                     AND r.parent_run_id IS NULL
                     AND r.status IN ('completed', 'failed', 'cancelled')
                     AND coalesce(r.finished_at, r.updated_at) < h.conversations_before)
                OR EXISTS (
                  SELECT 1 FROM missions mi
                   WHERE mi.tenant_id = c.tenant_id
                     AND mi.conversation_id = c.id
                     AND mi.status IN ('done', 'failed', 'cancelled')
                     AND coalesce(mi.finished_at, mi.updated_at) < h.conversations_before)
                OR EXISTS (
                  SELECT 1 FROM conversation_summaries s
                   WHERE s.conversation_id = c.id
                     AND s.reflects_since < h.conversations_before))
           AND NOT EXISTS (
             SELECT 1 FROM agent_runs r
              WHERE r.tenant_id = c.tenant_id
                AND r.conversation_id = c.id
                AND r.status IN ('queued', 'running', 'awaiting_approval'))
         ORDER BY c.updated_at
         LIMIT least(greatest(p_batch, 1), 500)
      ) picked
     ORDER BY picked.updated_at
     LIMIT least(greatest(p_batch, 1), 500)
  ),
  -- Those alone locked, as they were chosen, as a turn locks its own (its
  -- keys unchanged: a row that only names it is inserted without waiting,
  -- a message or a turn waits for the statement's end): a conversation a
  -- turn holds is skipped, and a run started meanwhile is read as the
  -- statement began. One skipped or left is not replaced: the batch comes
  -- back short, and the next pass takes what remains.
  chosen AS (
    SELECT c.tenant_id, c.id, h.conversations_before AS before
      FROM conversations c
      JOIN candidates k ON k.tenant_id = c.tenant_id AND k.id = c.id
      JOIN horizons h ON h.tenant_id = c.tenant_id
     WHERE NOT EXISTS (
         SELECT 1 FROM agent_runs r
          WHERE r.tenant_id = c.tenant_id
            AND r.conversation_id = c.id
            AND r.status IN ('queued', 'running', 'awaiting_approval'))
     FOR NO KEY UPDATE OF c SKIP LOCKED
  ),
  -- The requests ended before the horizon, with their sub-agents' runs,
  -- events, tool calls and approvals (their keys cascade).
  runs_gone AS (
    DELETE FROM agent_runs r
     USING chosen
     WHERE r.tenant_id = chosen.tenant_id
       AND r.conversation_id = chosen.id
       AND r.created_at < chosen.before
       AND r.parent_run_id IS NULL
       AND r.status IN ('completed', 'failed', 'cancelled')
       AND coalesce(r.finished_at, r.updated_at) < chosen.before
    RETURNING r.tenant_id
  ),
  messages_gone AS (
    DELETE FROM messages m
     USING chosen
     WHERE m.tenant_id = chosen.tenant_id
       AND m.conversation_id = chosen.id
       AND m.created_at < chosen.before
    RETURNING m.tenant_id, m.conversation_id
  ),
  missions_gone AS (
    DELETE FROM missions mi
     USING chosen
     WHERE mi.tenant_id = chosen.tenant_id
       AND mi.conversation_id = chosen.id
       AND mi.status IN ('done', 'failed', 'cancelled')
       AND coalesce(mi.finished_at, mi.updated_at) < chosen.before
    RETURNING mi.tenant_id
  ),
  -- A summary whose text reflects a message from before the horizon keeps
  -- its place, its text erased; one whose last message goes goes with it
  -- (its key cascades).
  summaries_erased AS (
    UPDATE conversation_summaries s
       SET content = NULL, reflects_since = NULL, folded_messages = 0, updated_at = now()
      FROM chosen
     WHERE s.tenant_id = chosen.tenant_id
       AND s.conversation_id = chosen.id
       AND s.reflects_since < chosen.before
       AND NOT EXISTS (
         SELECT 1 FROM messages t
          WHERE t.tenant_id = s.tenant_id
            AND t.id = s.through_message_id
            AND t.created_at < chosen.before)
    RETURNING s.tenant_id
  ),
  -- Its owner is told up to when its messages went.
  marked AS (
    UPDATE conversations c
       SET messages_purged_before = chosen.before
      FROM chosen
     WHERE c.tenant_id = chosen.tenant_id
       AND c.id = chosen.id
       AND EXISTS (
         SELECT 1 FROM messages_gone g
          WHERE g.tenant_id = chosen.tenant_id AND g.conversation_id = chosen.id)
    RETURNING 1
  ),
  lost AS (
    SELECT chosen.tenant_id,
           count(*)::integer AS conversations,
           (SELECT count(*) FROM messages_gone g WHERE g.tenant_id = chosen.tenant_id)::integer
             AS messages,
           (SELECT count(*) FROM runs_gone g WHERE g.tenant_id = chosen.tenant_id)::integer
             AS runs,
           (SELECT count(*) FROM missions_gone g WHERE g.tenant_id = chosen.tenant_id)::integer
             AS missions
      FROM chosen
     GROUP BY chosen.tenant_id
  ),
  audited AS (
    INSERT INTO audit_log (tenant_id, actor_type, action, outcome, metadata)
    SELECT lost.tenant_id, 'system', 'conversation.messages_purged', 'success',
           jsonb_build_object('conversations', lost.conversations, 'messages', lost.messages,
                              'runs', lost.runs, 'missions', lost.missions)
      FROM lost
    RETURNING 1
  )
  SELECT lost.tenant_id, lost.conversations, lost.messages, lost.runs, lost.missions FROM lost
$$;

REVOKE ALL ON FUNCTION system_purge_old_messages(integer) FROM PUBLIC;

GRANT EXECUTE ON FUNCTION system_purge_old_messages(integer) TO mimorya_app;
