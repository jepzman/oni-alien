\set QUIET on
\pset pager off
SET max_parallel_workers_per_gather = 0;
\echo == 1. retention: remove January 2027 from the flat table
SELECT count(*) AS january_rows FROM scans_flat WHERE scanned_at < '2027-02-01' \gset
\echo :january_rows rows to remove
\timing on
DELETE FROM scans_flat WHERE scanned_at < '2027-02-01';
\timing off
SELECT n_dead_tup AS dead_tuples_left FROM pg_stat_user_tables WHERE relname = 'scans_flat' \gset
SELECT pg_size_pretty(pg_total_relation_size('scans_flat')) AS flat_size_after_delete;
\echo == 2. retention: remove January 2027 from the partitioned table
\timing on
ALTER TABLE scans_part DETACH PARTITION scans_part_2027_01;
DROP TABLE scans_part_2027_01;
\timing off
SELECT count(*) AS rows_left FROM scans_part;
\echo == 3. adding next month: ATTACH PARTITION, with and without a matching CHECK constraint
CREATE TABLE scans_part_2027_09 (LIKE scans_part INCLUDING DEFAULTS);
INSERT INTO scans_part_2027_09 (id, ticket_id, scanned_at, gate)
  SELECT 6000000 + g, 1 + (random()*1000000)::bigint, timestamptz '2027-09-01' + random() * interval '29 days', 'gate-1' FROM generate_series(1, 700000) g;
ALTER TABLE scans_part_2027_09 ADD PRIMARY KEY (id, scanned_at);
\echo -- no CHECK constraint: PostgreSQL must scan the table to prove every row belongs
\timing on
ALTER TABLE scans_part ATTACH PARTITION scans_part_2027_09 FOR VALUES FROM ('2027-09-01') TO ('2027-10-01');
\timing off
ALTER TABLE scans_part DETACH PARTITION scans_part_2027_09;
ALTER TABLE scans_part_2027_09 ADD CONSTRAINT sep_range CHECK (scanned_at >= '2027-09-01' AND scanned_at < '2027-10-01');
\echo -- with a validated CHECK constraint that proves it
\timing on
ALTER TABLE scans_part ATTACH PARTITION scans_part_2027_09 FOR VALUES FROM ('2027-09-01') TO ('2027-10-01');
\timing off
