-- what happens when nobody created next month's partition
INSERT INTO scans_part (ticket_id, scanned_at, gate) VALUES (1, '2027-10-15 10:00+00', 'gate-1');
-- a DEFAULT partition catches strays, at a price
CREATE TABLE scans_part_default PARTITION OF scans_part DEFAULT;
INSERT INTO scans_part (ticket_id, scanned_at, gate) VALUES (1, '2027-10-15 10:00+00', 'gate-1');
SELECT tableoid::regclass AS landed_in, count(*) FROM scans_part WHERE scanned_at >= '2027-10-01' GROUP BY 1;
-- creating October now must scan the default partition for rows that belong to it
CREATE TABLE scans_part_2027_10 PARTITION OF scans_part FOR VALUES FROM ('2027-10-01') TO ('2027-11-01');
