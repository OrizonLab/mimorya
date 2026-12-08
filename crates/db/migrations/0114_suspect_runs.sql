-- A run starts held to a suspect external content an earlier run of its
-- conversation read (ADR-257): the runs so held, each conversation's
-- found without reading the state of every earlier run, which holds its
-- history and its tools' results. Sub-agents' runs aside: their suspicion
-- is their parent's.
CREATE INDEX agent_runs_suspect_idx ON agent_runs (conversation_id, created_at)
  WHERE parent_run_id IS NULL
    AND (state->>'externalSuspect' = 'true' OR state ? 'earlierSuspect');
