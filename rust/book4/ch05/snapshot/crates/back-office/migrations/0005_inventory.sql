-- Book 3, chapter 16 · inventory at weighted average cost. Only goods the shop buys and sells as they are (ground
-- coffee, beans, bananas) are tracked; drinks and bread made on the premises aren't (their ingredients would be).

INSERT INTO accounts (code, name, kind) VALUES ('5020', 'Inventory shrinkage', 'expense');

-- ANCHOR: stock
-- What's on hand of each tracked product, and what it cost: the average cost is value / quantity. Keeping the total
-- value rather than a rounded unit cost means nothing is lost to rounding: the last unit out takes what's left.
-- Quantity can go below zero when the tills sell what wasn't received yet; last_unit_cost prices those units.
CREATE TABLE stock (
    barcode                  TEXT   PRIMARY KEY REFERENCES products (barcode),
    quantity                 BIGINT NOT NULL,
    value_centavos           BIGINT NOT NULL,
    last_unit_cost_centavos  BIGINT NOT NULL CHECK (last_unit_cost_centavos >= 0)
);

-- Every change to the stock, with the cost that moved: in (+) from receipts and returns, out (-) to sales and counts.
CREATE TABLE stock_movements (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    barcode        TEXT   NOT NULL REFERENCES products (barcode),
    moved_on       DATE   NOT NULL,
    kind           TEXT   NOT NULL CHECK (kind IN ('receipt', 'sale', 'return', 'count')),
    quantity       BIGINT NOT NULL CHECK (quantity <> 0),
    value_centavos BIGINT NOT NULL,
    reference      TEXT   NOT NULL,                       -- the supplier's invoice, the till's invoice or memo
    entry_id       BIGINT REFERENCES journal_entries (id), -- the entry that moved the cost in the books
    CHECK (sign(quantity) = sign(value_centavos) OR value_centavos = 0)
);
CREATE INDEX stock_movements_by_product ON stock_movements (barcode, id);

CREATE TRIGGER stock_movements_append_only BEFORE UPDATE OR DELETE ON stock_movements
    FOR EACH ROW EXECUTE FUNCTION refuse_ledger_change();
-- ANCHOR_END: stock
