-- Book 4, chapter 5 · the catalogue as a feed for the tills: every product as it was added or changed, numbered in
-- order, so a till asks for "everything after 41" and can't miss a change or see one twice. A trigger records
-- each insert and update, whichever client made it, in the change's own transaction. A price scheduled for later
-- is recorded ahead of time, with the time it takes effect, so tills apply it then even if they're offline.

-- The till has always known which products may take a senior citizen or PWD discount (Book 2); now the back
-- office does too, so the feed can tell a till about a new product completely.
ALTER TABLE products ADD COLUMN discountable BOOLEAN NOT NULL DEFAULT true;
UPDATE products SET discountable = false WHERE barcode = '4801000000061'; -- the sample's ground coffee, as on the till

-- ANCHOR: feed
CREATE TABLE catalogue_changes (
    seq            BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    barcode        TEXT        NOT NULL REFERENCES products (barcode),
    name           TEXT        NOT NULL,
    price_centavos BIGINT      NOT NULL CHECK (price_centavos >= 0),
    vat            TEXT        NOT NULL CHECK (vat IN ('V', 'E', 'Z')),
    discountable   BOOLEAN     NOT NULL,
    effective_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- false only for a scheduled price that hasn't reached the back office's own products table yet
    applied        BOOLEAN     NOT NULL DEFAULT true
);

-- Today's catalogue, as the first changes: a new till's first request gets every product.
INSERT INTO catalogue_changes (barcode, name, price_centavos, vat, discountable)
SELECT barcode, name, price_centavos, vat, discountable FROM products ORDER BY barcode;

-- Numbers are handed out at insert, but a till sees a change only when its transaction commits: two writers could
-- commit 10 before 9, and a till that read in between would move its cursor past 9 for good. One writer at a time,
-- until it commits, keeps commit order and number order the same (as the audit trail does, Book 3 chapter 19).
CREATE FUNCTION record_catalogue_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(19021);
    INSERT INTO catalogue_changes (barcode, name, price_centavos, vat, discountable)
    VALUES (NEW.barcode, NEW.name, NEW.price_centavos, NEW.vat, NEW.discountable);
    RETURN NULL;
END $$;

CREATE TRIGGER products_feed AFTER INSERT OR UPDATE ON products
    FOR EACH ROW EXECUTE FUNCTION record_catalogue_change();
-- ANCHOR_END: feed

DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'back_office_app') THEN
        GRANT UPDATE ON catalogue_changes TO back_office_app;  -- marking a scheduled price applied
    END IF;
END $$;
