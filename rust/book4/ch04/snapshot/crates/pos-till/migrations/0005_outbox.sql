-- Book 4, chapter 4 · the outbox: every sale's message for the back office, written in the same transaction as the
-- sale, and sent by a background task when the network allows. A row is never deleted: once delivered it records
-- when and with what answer, and a held row waits for a person (chapter 6).
-- ANCHOR: outbox
CREATE TABLE outbox (
    id           INTEGER PRIMARY KEY,
    kind         TEXT    NOT NULL CHECK (kind IN ('sale', 'refund')),
    number       INTEGER NOT NULL,
    body         TEXT    NOT NULL,                -- the JSON, exactly as it will be sent, every time
    attempts     INTEGER NOT NULL DEFAULT 0,
    due_at       INTEGER NOT NULL DEFAULT 0,      -- Unix seconds; 0: now
    last_error   TEXT,
    delivered_at TEXT,                            -- with the status in `answer`
    held_at      TEXT,
    answer       TEXT,
    UNIQUE (kind, number)
);
-- ANCHOR_END: outbox
