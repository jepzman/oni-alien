-- Book 2, chapter 14 · each sale's VAT breakdown, for the X and Z readings, and the Z readings themselves.
-- Sales saved before this migration have zeros here: a real till stores the breakdown from its first sale.
ALTER TABLE sales ADD COLUMN gross_centavos      INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sales ADD COLUMN vatable_centavos    INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sales ADD COLUMN vat_centavos        INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sales ADD COLUMN exempt_centavos     INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sales ADD COLUMN zero_rated_centavos INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sales ADD COLUMN discount_centavos   INTEGER NOT NULL DEFAULT 0;

CREATE TABLE z_readings (
    z_counter                INTEGER PRIMARY KEY,  -- 1, 2, 3, …: the reset counter, never reused
    taken_at                 TEXT    NOT NULL,
    first_invoice            INTEGER,              -- NULL when there was no sale since the last Z reading
    last_invoice             INTEGER,
    old_grand_total_centavos INTEGER NOT NULL,
    new_grand_total_centavos INTEGER NOT NULL,
    report                   TEXT    NOT NULL
);
