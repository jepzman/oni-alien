-- no check first: just try, and let the constraint decide
INSERT INTO seat_sales (event_id, seat, buyer)
VALUES (1, 'A1', current_setting('lab.buyer'))
ON CONFLICT (event_id, seat) DO NOTHING
RETURNING buyer || ' got seat A1' AS result;
