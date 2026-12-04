\set QUIET on
\pset pager off
CREATE OR REPLACE FUNCTION relfile() RETURNS oid LANGUAGE sql AS $$ SELECT relfilenode FROM pg_class WHERE relname = 'scans' $$;
SELECT relfile() AS file_before \gset
\echo == 1. ADD COLUMN, nullable
\timing on
ALTER TABLE scans ADD COLUMN note text;
\timing off
SELECT relfile() = :file_before AS same_file;
\echo == 2. ADD COLUMN with a constant DEFAULT (PostgreSQL 11 and later)
\timing on
ALTER TABLE scans ADD COLUMN status text NOT NULL DEFAULT 'ok';
\timing off
SELECT relfile() = :file_before AS same_file;
\echo == 3. ADD COLUMN with a volatile DEFAULT
\timing on
ALTER TABLE scans ADD COLUMN token double precision NOT NULL DEFAULT random();
\timing off
SELECT relfile() = :file_before AS same_file;
SELECT relfile() AS file_before \gset
\echo == 4. int -> bigint
\timing on
ALTER TABLE scans ALTER COLUMN id TYPE bigint;
\timing off
SELECT relfile() = :file_before AS same_file;
SELECT relfile() AS file_before \gset
\echo == 5. timestamp -> timestamptz, session TimeZone = UTC
SHOW timezone;
\timing on
ALTER TABLE scans ALTER COLUMN scanned_at TYPE timestamptz;
\timing off
SELECT relfile() = :file_before AS same_file;
\timing on
ALTER TABLE scans ALTER COLUMN scanned_at TYPE timestamp;   -- put it back (also instant for UTC)
\timing off
SELECT relfile() AS file_before \gset
\echo == 6. the same change when TimeZone is Europe/Lisbon
SET timezone = 'Europe/Lisbon';
\timing on
ALTER TABLE scans ALTER COLUMN scanned_at TYPE timestamptz;
\timing off
SELECT relfile() = :file_before AS same_file;
RESET timezone;
