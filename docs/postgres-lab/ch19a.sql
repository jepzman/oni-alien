\set QUIET on
\pset pager off
SET max_parallel_workers_per_gather = 0;
\o /dev/null
SELECT count(*) FROM scans_flat WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
SELECT count(*) FROM scans_flat WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
SELECT count(*) FROM scans_part WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
SELECT count(*) FROM scans_part WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
\o
\echo == 1. one day of scans, flat table
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, BUFFERS) SELECT count(*) FROM scans_flat WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
\echo == 2. the same query, partitioned table
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, BUFFERS) SELECT count(*) FROM scans_part WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11';
\echo == 3. a filter that does not mention the partition key
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, BUFFERS OFF) SELECT count(*) FROM scans_part WHERE id = 123456;
\echo == 4. the primary key must include the partition key
CREATE TABLE scans_bad (id bigint PRIMARY KEY, scanned_at timestamptz NOT NULL) PARTITION BY RANGE (scanned_at);
