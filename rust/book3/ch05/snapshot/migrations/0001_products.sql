-- Book 3, chapter 3 · the catalogue, in Postgres. Money in centavos, as everywhere in the series.
-- The checks repeat the API's validation on purpose: the database is the last line, for every client.
CREATE TABLE products (
    barcode        TEXT        PRIMARY KEY CHECK (barcode ~ '^[0-9]{13}$'),
    name           TEXT        NOT NULL CHECK (length(trim(name)) > 0),
    price_centavos BIGINT      NOT NULL CHECK (price_centavos >= 0),
    vat            TEXT        NOT NULL CHECK (vat IN ('V', 'E', 'Z')),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Every price change is kept, with the old and new price, in the same transaction as the change itself.
CREATE TABLE price_changes (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    barcode      TEXT        NOT NULL REFERENCES products (barcode),
    old_centavos BIGINT      NOT NULL,
    new_centavos BIGINT      NOT NULL,
    changed_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
