-- Book 2, chapter 13 · a voided invoice keeps its number and its row in sales; the void is a fact of its own.
CREATE TABLE voids (
    invoice_number INTEGER PRIMARY KEY REFERENCES sales (invoice_number),
    voided_at      TEXT    NOT NULL,
    reason         TEXT    NOT NULL CHECK (length(trim(reason)) > 0)
);
