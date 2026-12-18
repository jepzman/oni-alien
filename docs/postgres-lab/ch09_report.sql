-- the analyst's report: a transaction that reads tickets and then stays open
BEGIN;
SELECT count(*) FROM tickets;
SELECT pg_sleep(8);     -- the analyst reads the numbers
COMMIT;
