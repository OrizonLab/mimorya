-- What a person reads says « l’assistant » (ADR-229,
-- docs/REDACTION_INTERFACE.md). Only words change, never what a role grants
-- nor how a run ends:
--   * the platform's « Collaborateur » role of the companies already there
--     takes the template's description, where the company left it as the
--     platform wrote it (migration 0039); one it rewrote keeps its own;
--   * a sub-agent is a « specialised assistant » to the people who read its
--     stop: the reason a run's end gives its children still running says
--     so, as the platform's own end of them does (`services/runs/sub_runs.rs`).
--     Runs already ended keep the reason they were given.

UPDATE roles
   SET description = 'Accès de base : converser avec l’assistant, consulter l’organisation, la mémoire et les documents.',
       updated_at = now()
 WHERE is_system
   AND key = 'member'
   AND description = 'Accès de base : converser avec l’agent, consulter l’organisation, la mémoire et les documents.';

CREATE OR REPLACE FUNCTION agent_runs_end_sub_runs() RETURNS trigger
LANGUAGE plpgsql
SET search_path = public, pg_temp
AS $$
BEGIN
  IF NEW.status IN ('completed', 'failed', 'cancelled')
     AND OLD.status NOT IN ('completed', 'failed', 'cancelled') THEN
    UPDATE agent_runs
       SET status = 'failed',
           error = 'Assistant spécialisé interrompu : la demande qui l’avait lancé s’est arrêtée.',
           finished_at = now(),
           updated_at = now()
     WHERE parent_run_id = NEW.id
       AND status = 'running';
  END IF;
  RETURN NULL;
END
$$;
