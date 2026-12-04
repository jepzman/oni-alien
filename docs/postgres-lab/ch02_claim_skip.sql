BEGIN;
SELECT seat FROM seat_holds WHERE held_by IS NULL ORDER BY seat LIMIT 1 FOR UPDATE SKIP LOCKED \gset
SELECT current_setting('lab.buyer') || ' claims ' || :'seat' AS claim;
SELECT pg_sleep(2);                -- the app takes two seconds to build the order
UPDATE seat_holds SET held_by = current_setting('lab.buyer') WHERE seat = :'seat';
COMMIT;
