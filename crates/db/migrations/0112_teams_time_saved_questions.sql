-- The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
-- Teams (ADR-251): a message of its own under the answer to a request, its
-- five answers as the buttons of a card. A button pressed comes back as a
-- message carrying what the client writes and naming the card it was
-- pressed on (`replyToId`), not what that card showed: the platform keeps,
-- with the answer the question follows, the activity the Bot Connector
-- numbered the question's card with, so that a button counts only on the
-- card of the request it names, in that conversation. An identifier only,
-- never what was written; it goes with its answer.
ALTER TABLE gateway_replies
  ADD COLUMN question_activity_id text,
  ADD CONSTRAINT gateway_replies_question_activity
    CHECK (question_activity_id ~ '^[!-~]+$' AND char_length(question_activity_id) <= 512);

CREATE INDEX gateway_replies_question ON gateway_replies (thread_id, question_activity_id)
  WHERE question_activity_id IS NOT NULL;
