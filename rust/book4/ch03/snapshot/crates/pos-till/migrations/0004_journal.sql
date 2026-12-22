-- Book 2, chapter 15 · the electronic journal: a copy of every document the till issues, in order, never changed.
CREATE TABLE journal (
    seq       INTEGER PRIMARY KEY,  -- 1, 2, 3, …
    at        TEXT    NOT NULL,
    kind      TEXT    NOT NULL CHECK (kind IN ('invoice', 'void', 'z-reading')),
    document  TEXT    NOT NULL,     -- exactly as printed or shown
    prev_hash TEXT    NOT NULL,     -- the hash of the entry before (64 zeros for the first)
    hash      TEXT    NOT NULL      -- SHA-256 of prev_hash, seq, at, kind and document
);

-- Accidents and casual edits are refused outright. (Anyone who can drop these triggers can edit the file; the
-- hash chain is what shows that they did.)
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'the electronic journal is append-only'); END;
CREATE TRIGGER journal_no_delete BEFORE DELETE ON journal
BEGIN SELECT RAISE(ABORT, 'the electronic journal is append-only'); END;
