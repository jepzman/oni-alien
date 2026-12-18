\set QUIET on
\pset pager off
SET max_parallel_workers_per_gather = 0;
SET work_mem = '4MB';
\echo == work_mem 4MB
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY ON, BUFFERS OFF)
SELECT order_id, sum(price) FROM tickets GROUP BY order_id ORDER BY 2 DESC LIMIT 5;
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY ON, BUFFERS OFF)
SELECT * FROM tickets ORDER BY price, id;
SET work_mem = '256MB';
\echo == work_mem 256MB
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY ON, BUFFERS OFF)
SELECT order_id, sum(price) FROM tickets GROUP BY order_id ORDER BY 2 DESC LIMIT 5;
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY ON, BUFFERS OFF)
SELECT * FROM tickets ORDER BY price, id;
