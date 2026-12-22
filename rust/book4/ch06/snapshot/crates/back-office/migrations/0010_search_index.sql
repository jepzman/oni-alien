-- Book 3, chapter 23 · product search is `name ILIKE '%coffee%'` (chapter 3). A b-tree index can't help with a
-- pattern that starts with %, so every search read the whole table. A trigram index can: it indexes every
-- three-letter piece of each name, and Postgres uses it for ILIKE patterns of three letters or more.
-- pg_trgm is a trusted extension: the database's owner may create it.
-- ANCHOR: index
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE INDEX products_name_trigrams ON products USING gin (name gin_trgm_ops);
-- ANCHOR_END: index
