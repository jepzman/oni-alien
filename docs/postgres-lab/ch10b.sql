\echo === the same updates with fillfactor 70: pages keep room for the new versions
DROP TABLE IF EXISTS holds_ff;
CREATE TABLE holds_ff (seat int PRIMARY KEY, fan bigint, expires_at timestamptz, note text) WITH (fillfactor = 70, autovacuum_enabled = false);
INSERT INTO holds_ff SELECT g, g, now() + interval '8 minutes', 'x' FROM generate_series(1, 100000) g;
SELECT pg_size_pretty(pg_relation_size('holds_ff')) AS size_before;
UPDATE holds_ff SET expires_at = expires_at + interval '1 minute';
UPDATE holds_ff SET expires_at = expires_at + interval '1 minute';
UPDATE holds_ff SET expires_at = expires_at + interval '1 minute';
UPDATE holds_ff SET expires_at = expires_at + interval '1 minute';
UPDATE holds_ff SET expires_at = expires_at + interval '1 minute';
SELECT pg_sleep(1);
SELECT pg_size_pretty(pg_relation_size('holds_ff')) AS size_after, n_tup_upd AS updates, n_tup_hot_upd AS hot_updates
FROM pg_stat_user_tables WHERE relname = 'holds_ff';
