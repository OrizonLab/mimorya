-- What each request the assistant handled came to (ADR-245), so that a
-- company sees what the platform brings it and each person what it brings
-- them. Written when the request's run ends, whatever path ended it (its
-- engine, the sweep of stuck runs, a mission stopped, a validation
-- expired), and kept when the run itself goes with its conversation: a
-- company may keep its conversations a month (ADR-195), its figures are
-- compared over two years. Nothing of what was asked or answered is kept:
-- who the request served and the unit they belonged to then, how it ended,
-- the actions validated and refused, the skill it loaded with the time
-- that skill was estimated to save then, and the person's own answer to
-- « Cette réponse vous a-t-elle fait gagner du temps ? ». Only requests:
-- a sub-agent's run belongs to its parent's, an evaluation opens none.
CREATE TABLE request_outcomes (
  tenant_id uuid NOT NULL REFERENCES tenants (id) ON DELETE CASCADE,
  -- The run's identifier alone: the outcome outlives it.
  run_id uuid NOT NULL,
  user_id uuid,
  org_unit_id uuid,
  outcome text NOT NULL CHECK (outcome IN ('completed', 'failed', 'cancelled')),
  actions_approved integer NOT NULL DEFAULT 0 CHECK (actions_approved >= 0),
  actions_refused integer NOT NULL DEFAULT 0 CHECK (actions_refused >= 0),
  skill_id uuid,
  skill_minutes integer CHECK (skill_minutes BETWEEN 1 AND 480),
  feedback_minutes integer CHECK (feedback_minutes IN (0, 5, 15, 30, 60)),
  feedback_at timestamptz,
  finished_at timestamptz NOT NULL,
  PRIMARY KEY (tenant_id, run_id),
  FOREIGN KEY (tenant_id, user_id) REFERENCES users (tenant_id, id)
    ON DELETE SET NULL (user_id),
  FOREIGN KEY (tenant_id, org_unit_id) REFERENCES org_units (tenant_id, id)
    ON DELETE SET NULL (org_unit_id),
  FOREIGN KEY (tenant_id, skill_id) REFERENCES skills (tenant_id, id)
    ON DELETE SET NULL (skill_id),
  -- An answer is given, with its time, to a request that came to its end
  -- without an action refused: the others count no time saved.
  CHECK ((feedback_minutes IS NULL) = (feedback_at IS NULL)),
  CHECK (feedback_minutes IS NULL OR (outcome = 'completed' AND actions_refused = 0))
);

-- A company's requests over a period, and a person's own.
CREATE INDEX request_outcomes_period_idx ON request_outcomes (tenant_id, finished_at);
CREATE INDEX request_outcomes_person_idx ON request_outcomes (tenant_id, user_id, finished_at)
  WHERE user_id IS NOT NULL;

ALTER TABLE request_outcomes ENABLE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON request_outcomes AS PERMISSIVE FOR ALL TO public
  USING (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = nullif(current_setting('app.tenant_id', true), '')::uuid);

GRANT SELECT, INSERT, UPDATE ON request_outcomes TO mimorya_app;

-- The time one use of a skill is estimated to save, in minutes: declared by
-- the catalogue for its skills, set by the company's administrators; none
-- for a skill the company wrote until one is set.
ALTER TABLE skills
  ADD COLUMN minutes_saved integer CHECK (minutes_saved BETWEEN 1 AND 480);

-- A request that ends records its outcome, in its company's transaction
-- (or the platform's sweep), with what its sub-agents did: the actions
-- validated and refused, and among the skills they loaded the one
-- estimated to save the most (a request saves its time once). Ending again
-- after a resumption rewrites the outcome, the person's answer kept.
CREATE FUNCTION agent_runs_record_outcome() RETURNS trigger
LANGUAGE plpgsql
SET search_path = public, pg_temp
AS $$
DECLARE
  v_unit uuid;
  v_skill uuid;
  v_minutes integer;
  v_approved integer;
  v_refused integer;
BEGIN
  IF NEW.parent_run_id IS NOT NULL
     OR NEW.status NOT IN ('completed', 'failed', 'cancelled')
     OR (TG_OP = 'UPDATE' AND OLD.status IN ('completed', 'failed', 'cancelled')) THEN
    RETURN NULL;
  END IF;

  SELECT m.org_unit_id INTO v_unit
    FROM org_memberships m
   WHERE m.tenant_id = NEW.tenant_id
     AND m.user_id = NEW.on_behalf_of_user_id
   ORDER BY m.is_primary DESC, m.created_at, m.org_unit_id
   LIMIT 1;

  SELECT s.id, s.minutes_saved INTO v_skill, v_minutes
    FROM tool_invocations t
    JOIN agent_runs r ON r.tenant_id = t.tenant_id AND r.id = t.run_id
    JOIN skills s ON s.tenant_id = t.tenant_id AND s.name = t.input ->> 'name'
   WHERE t.tenant_id = NEW.tenant_id
     AND (r.id = NEW.id OR r.parent_run_id = NEW.id)
     AND t.tool_name = 'skill_read'
     AND t.status = 'succeeded'
   ORDER BY s.minutes_saved DESC NULLS LAST, s.name
   LIMIT 1;

  SELECT count(*) FILTER (WHERE a.status = 'approved'),
         count(*) FILTER (WHERE a.status = 'rejected')
    INTO v_approved, v_refused
    FROM approvals a
    JOIN agent_runs r ON r.tenant_id = a.tenant_id AND r.id = a.run_id
   WHERE a.tenant_id = NEW.tenant_id
     AND (r.id = NEW.id OR r.parent_run_id = NEW.id);

  INSERT INTO request_outcomes (tenant_id, run_id, user_id, org_unit_id, outcome,
                                actions_approved, actions_refused, skill_id, skill_minutes,
                                finished_at)
  VALUES (NEW.tenant_id, NEW.id, NEW.on_behalf_of_user_id, v_unit, NEW.status,
          v_approved, v_refused, v_skill, v_minutes, coalesce(NEW.finished_at, now()))
  ON CONFLICT (tenant_id, run_id) DO UPDATE
    SET user_id = excluded.user_id,
        org_unit_id = excluded.org_unit_id,
        outcome = excluded.outcome,
        actions_approved = excluded.actions_approved,
        actions_refused = excluded.actions_refused,
        skill_id = excluded.skill_id,
        skill_minutes = excluded.skill_minutes,
        finished_at = excluded.finished_at,
        -- An answer stays only on a request that came to its end without
        -- an action refused.
        feedback_minutes = CASE WHEN excluded.outcome = 'completed'
                                 AND excluded.actions_refused = 0
                                THEN request_outcomes.feedback_minutes END,
        feedback_at = CASE WHEN excluded.outcome = 'completed'
                            AND excluded.actions_refused = 0
                           THEN request_outcomes.feedback_at END;
  RETURN NULL;
END
$$;

CREATE TRIGGER agent_runs_record_outcome
  AFTER INSERT OR UPDATE OF status ON agent_runs
  FOR EACH ROW EXECUTE FUNCTION agent_runs_record_outcome();

-- Outcomes kept twenty-five months (DATA_MODEL §5): a year compared with
-- the one before it, and the month under way. Deleted a batch at a time,
-- the oldest of all the companies first; each company that lost some finds
-- how many in its audit log, written by the platform in the same
-- statement. The horizon is the platform's: the figures a company compares
-- are not shortened by its conversations' duration.
CREATE FUNCTION system_purge_old_outcomes(p_batch integer)
RETURNS TABLE (tenant_id uuid, outcomes integer)
LANGUAGE sql
VOLATILE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  WITH candidates AS (
    SELECT picked.tenant_id, picked.run_id
      FROM tenants t
      CROSS JOIN LATERAL (
        SELECT o.tenant_id, o.run_id, o.finished_at
          FROM request_outcomes o
         WHERE o.tenant_id = t.id
           AND o.finished_at < now() - interval '25 months'
         ORDER BY o.finished_at
         LIMIT least(greatest(p_batch, 1), 5000)
      ) picked
     ORDER BY picked.finished_at
     LIMIT least(greatest(p_batch, 1), 5000)
  ),
  -- One a person's answer holds is skipped, never waited on: the next pass
  -- takes it.
  chosen AS (
    SELECT o.tenant_id, o.run_id
      FROM request_outcomes o
      JOIN candidates k ON k.tenant_id = o.tenant_id AND k.run_id = o.run_id
     FOR UPDATE OF o SKIP LOCKED
  ),
  deleted AS (
    DELETE FROM request_outcomes o
     USING chosen
     WHERE o.tenant_id = chosen.tenant_id AND o.run_id = chosen.run_id
    RETURNING o.tenant_id
  ),
  lost AS (
    SELECT d.tenant_id, count(*)::integer AS outcomes
      FROM deleted d
     GROUP BY d.tenant_id
  ),
  audited AS (
    INSERT INTO audit_log (tenant_id, actor_type, action, outcome, metadata)
    SELECT lost.tenant_id, 'system', 'request_outcome.purged', 'success',
           jsonb_build_object('outcomes', lost.outcomes)
      FROM lost
    RETURNING 1
  )
  SELECT lost.tenant_id, lost.outcomes FROM lost
$$;

REVOKE ALL ON FUNCTION system_purge_old_outcomes(integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION system_purge_old_outcomes(integer) TO mimorya_app;
