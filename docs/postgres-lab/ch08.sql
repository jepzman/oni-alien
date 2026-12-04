SET max_parallel_workers_per_gather = 0;
\timing on
\echo === 1. OFFSET: the 40,001st page of 25 rows
CREATE INDEX IF NOT EXISTS orders_created_id_idx ON orders (created_at, id);
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF, SUMMARY OFF)
SELECT id, created_at FROM orders ORDER BY created_at, id OFFSET 1000000 LIMIT 25;

\echo === 2. keyset: "the 25 after the last one you showed"
EXPLAIN (ANALYZE, BUFFERS, COSTS OFF, SUMMARY OFF)
SELECT id, created_at FROM orders
WHERE (created_at, id) > ('2025-06-01 00:00+00', 0)
ORDER BY created_at, id LIMIT 25;
