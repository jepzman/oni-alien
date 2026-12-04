-- Bruno wants D2 then D1
BEGIN;
UPDATE holds_demo SET held_by = 'Bruno' WHERE seat = 'D2';
SELECT pg_sleep(1);
UPDATE holds_demo SET held_by = 'Bruno' WHERE seat = 'D1';
COMMIT;
