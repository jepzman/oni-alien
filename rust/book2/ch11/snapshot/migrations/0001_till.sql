-- Book 2, chapter 6 · the till's own database, in its app data folder. Money in centavos, as everywhere.
CREATE TABLE products (
    barcode        TEXT    PRIMARY KEY,
    name           TEXT    NOT NULL,
    price_centavos INTEGER NOT NULL CHECK (price_centavos >= 0),
    treatment      TEXT    NOT NULL CHECK (treatment IN ('V', 'E', 'Z')),
    discountable   INTEGER NOT NULL CHECK (discountable IN (0, 1)),
    position       INTEGER NOT NULL
);

CREATE TABLE sales (
    invoice_number INTEGER PRIMARY KEY,
    sold_at        TEXT    NOT NULL,
    total_centavos INTEGER NOT NULL,
    receipt        TEXT    NOT NULL
);

CREATE TABLE sale_lines (
    invoice_number  INTEGER NOT NULL REFERENCES sales (invoice_number),
    description     TEXT    NOT NULL,
    quantity        INTEGER NOT NULL CHECK (quantity > 0),
    amount_centavos INTEGER NOT NULL
);
