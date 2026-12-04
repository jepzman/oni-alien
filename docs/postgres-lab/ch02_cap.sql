BEGIN ISOLATION LEVEL :iso;
SELECT remaining FROM capacity WHERE event_id = 1;
SELECT pg_sleep(1);
UPDATE capacity SET remaining = remaining - 1 WHERE event_id = 1;
COMMIT;
