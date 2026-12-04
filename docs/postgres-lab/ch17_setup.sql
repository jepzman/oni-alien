DROP TABLE IF EXISTS scans;
CREATE TABLE scans (
  id         integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  ticket_id  bigint NOT NULL,
  scanned_at timestamp NOT NULL,          -- the 2023 mistake: no time zone
  gate       text NOT NULL
);
INSERT INTO scans (ticket_id, scanned_at, gate)
SELECT (random()*1000000)::bigint + 1,
       timestamp '2027-01-01' + random() * interval '240 days',
       'gate-' || (1 + (random()*7)::int)
FROM generate_series(1, 3000000);
ANALYZE scans;
SELECT pg_size_pretty(pg_table_size('scans')) AS table_size, count(*) AS rows FROM scans;
