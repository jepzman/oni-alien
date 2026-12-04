BEGIN ISOLATION LEVEL REPEATABLE READ;
SELECT count(*) FROM holds_bloat;      -- takes the snapshot
SELECT pg_sleep(8);
COMMIT;
