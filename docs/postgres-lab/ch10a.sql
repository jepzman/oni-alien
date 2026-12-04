CREATE EXTENSION IF NOT EXISTS pgstattuple;
DROP TABLE IF EXISTS holds_bloat;
CREATE TABLE holds_bloat (seat int PRIMARY KEY, fan bigint, expires_at timestamptz, note text);
ALTER TABLE holds_bloat SET (autovacuum_enabled = false);      -- so we can watch the mess build up
INSERT INTO holds_bloat SELECT g, g, now() + interval '8 minutes', 'x' FROM generate_series(1, 100000) g;

\echo === 1. fresh table
SELECT count(*) AS rows, pg_size_pretty(pg_relation_size('holds_bloat')) AS size FROM holds_bloat;

\echo === 2. every hold is refreshed five times (a buyer extends the countdown)
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
SELECT pg_sleep(1);
SELECT count(*) AS rows, pg_size_pretty(pg_relation_size('holds_bloat')) AS size FROM holds_bloat;
SELECT n_tup_upd AS updates, n_tup_hot_upd AS hot_updates, n_dead_tup AS dead_now FROM pg_stat_user_tables WHERE relname = 'holds_bloat';

\echo === 3. VACUUM: dead space becomes reusable, the file does not shrink
VACUUM holds_bloat;
SELECT pg_size_pretty(pg_relation_size('holds_bloat')) AS size,
       round(free_percent::numeric, 1) AS free_pct FROM pgstattuple('holds_bloat');

\echo === 4. five more refreshes after vacuum: the file does not grow
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute';
SELECT pg_size_pretty(pg_relation_size('holds_bloat')) AS size;

\echo === 5. VACUUM FULL rewrites the table (and takes ACCESS EXCLUSIVE while it does)
VACUUM FULL holds_bloat;
SELECT pg_size_pretty(pg_relation_size('holds_bloat')) AS size;
