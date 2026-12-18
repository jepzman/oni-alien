-- Book 4, chapter 5 · the back office's catalogue changes, as the till pulled them: kept until their time comes,
-- then applied to the products table. `seq` is the change's number in the back office's feed, and the till's
-- cursor is the highest one it has.
-- ANCHOR: feed
CREATE TABLE catalogue_feed (
    seq     INTEGER PRIMARY KEY,
    body    TEXT    NOT NULL,              -- the change as the back office sent it (pos-protocol's JSON)
    applied INTEGER NOT NULL DEFAULT 0 CHECK (applied IN (0, 1))
);
-- Which change last set each product: a change older than that brings only its price (pos-sync's `apply_due`).
ALTER TABLE products ADD COLUMN seq INTEGER NOT NULL DEFAULT 0;
-- ANCHOR_END: feed
