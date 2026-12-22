-- Ana wants D1 then D2
BEGIN;
UPDATE holds_demo SET held_by = 'Ana' WHERE seat = 'D1';
SELECT pg_sleep(1);
UPDATE holds_demo SET held_by = 'Ana' WHERE seat = 'D2';
COMMIT;
