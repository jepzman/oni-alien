SET max_parallel_workers_per_gather = 0;
\echo === 1 (continued). the index in use
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY OFF)
SELECT id FROM orders WHERE event_id = 500 AND created_at >= '2025-04-01' ORDER BY created_at LIMIT 10;
\echo ...and the same index cannot help a query that skips its first column
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY OFF)
SELECT id FROM orders WHERE created_at >= '2025-04-01' AND created_at < '2025-04-02';

\echo === 5. BRIN: tiny, for a column that follows the physical order
DROP TABLE IF EXISTS scan_log;
CREATE TABLE scan_log AS
  SELECT g AS id, timestamptz '2027-01-01' + g * interval '1 second' AS scanned_at
  FROM generate_series(1, 3000000) AS g;
CREATE INDEX scan_log_btree ON scan_log (scanned_at);
CREATE INDEX scan_log_brin  ON scan_log USING brin (scanned_at);
SELECT relname, pg_size_pretty(pg_relation_size(oid)) AS size FROM pg_class WHERE relname LIKE 'scan_log%' ORDER BY relname;
