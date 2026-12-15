-- Book 1, Chapter 19 · the shop's first tables. Applied in order by sqlx::migrate!.
CREATE TABLE products (
    barcode        INTEGER PRIMARY KEY,
    name           TEXT    NOT NULL,
    price_centavos INTEGER NOT NULL CHECK (price_centavos >= 0),
    on_shelf       INTEGER NOT NULL DEFAULT 0 CHECK (on_shelf >= 0)
);

CREATE TABLE sales (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    sold_at        TEXT    NOT NULL, -- '2026-12-15 09:42'
    total_centavos INTEGER NOT NULL
);

CREATE TABLE sale_lines (
    sale_id         INTEGER NOT NULL REFERENCES sales (id),
    barcode         INTEGER NOT NULL REFERENCES products (barcode),
    quantity        INTEGER NOT NULL CHECK (quantity > 0),
    amount_centavos INTEGER NOT NULL
);
