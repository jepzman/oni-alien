-- Book 4, chapter 6 · a held message a person has dealt with: it stays in the outbox, as everything does, with
-- when and what they decided, and is no longer shown as waiting for someone.
ALTER TABLE outbox ADD COLUMN resolved_at TEXT;
ALTER TABLE outbox ADD COLUMN resolution TEXT;
