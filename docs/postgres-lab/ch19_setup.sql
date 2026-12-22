\set QUIET on
DROP TABLE IF EXISTS scans_flat, scans_part CASCADE;
CREATE TABLE scans_flat (
  id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  ticket_id bigint NOT NULL, scanned_at timestamptz NOT NULL, gate text NOT NULL);
INSERT INTO scans_flat (ticket_id, scanned_at, gate)
SELECT (random()*1000000)::bigint + 1, timestamptz '2027-01-01' + random() * interval '243 days', 'gate-' || (1 + (random()*7)::int)
FROM generate_series(1, 6000000);
CREATE INDEX scans_flat_at ON scans_flat (scanned_at);
CREATE TABLE scans_part (
  id bigint GENERATED ALWAYS AS IDENTITY,
  ticket_id bigint NOT NULL, scanned_at timestamptz NOT NULL, gate text NOT NULL,
  PRIMARY KEY (id, scanned_at)
) PARTITION BY RANGE (scanned_at);
DO $$ DECLARE m date; BEGIN
  FOR m IN SELECT generate_series(date '2027-01-01', date '2027-08-01', interval '1 month')::date LOOP
    EXECUTE format('CREATE TABLE scans_part_%s PARTITION OF scans_part FOR VALUES FROM (%L) TO (%L)',
                   to_char(m,'YYYY_MM'), m, (m + interval '1 month')::date);
  END LOOP;
END $$;
CREATE INDEX scans_part_at ON scans_part (scanned_at);
INSERT INTO scans_part (id, ticket_id, scanned_at, gate) OVERRIDING SYSTEM VALUE SELECT id, ticket_id, scanned_at, gate FROM scans_flat;
ANALYZE scans_flat; ANALYZE scans_part;
SELECT 'flat' AS table_, pg_size_pretty(pg_total_relation_size('scans_flat')) AS size, count(*) FROM scans_flat
UNION ALL SELECT 'partitioned (8 partitions)', pg_size_pretty(sum(pg_total_relation_size(c.oid))), (SELECT count(*) FROM scans_part)
FROM pg_inherits i JOIN pg_class c ON c.oid = i.inhrelid WHERE i.inhparent = 'scans_part'::regclass;
