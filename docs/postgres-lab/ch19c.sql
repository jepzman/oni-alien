\set QUIET on
\pset pager off
DROP TABLE IF EXISTS scans_daily;
CREATE TABLE scans_daily (id bigint, scanned_at timestamptz NOT NULL, gate text) PARTITION BY RANGE (scanned_at);
DO $$ DECLARE d date; BEGIN
  FOR d IN SELECT generate_series(date '2025-01-01', date '2027-09-27', interval '1 day')::date LOOP
    EXECUTE format('CREATE TABLE scans_daily_%s PARTITION OF scans_daily FOR VALUES FROM (%L) TO (%L)', to_char(d,'YYYYMMDD'), d, d + 1);
  END LOOP; END $$;
SELECT count(*) AS partitions FROM pg_inherits WHERE inhparent = 'scans_daily'::regclass;
CREATE INDEX ON scans_daily (scanned_at);
\echo -- planning time, query WITH the partition key (pruned to one partition), run three times
\pset format unaligned
\pset tuples_only on
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11' \g |grep "Planning Time"
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11' \g |grep "Planning Time"
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11' \g |grep "Planning Time"
\echo -- planning time, query WITHOUT the partition key (all partitions), three times
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE id = 42 \g |grep "Planning Time"
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE id = 42 \g |grep "Planning Time"
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_daily WHERE id = 42 \g |grep "Planning Time"
\echo -- for comparison, the 8-partition table, WITH the key
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_part WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11' \g |grep "Planning Time"
EXPLAIN (SUMMARY ON, COSTS OFF) SELECT count(*) FROM scans_part WHERE scanned_at >= '2027-05-10' AND scanned_at < '2027-05-11' \g |grep "Planning Time"
\pset tuples_only off
DROP TABLE scans_daily;
