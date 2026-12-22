-- check, think for a second, then insert: the shape of the 2026 bug
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM seat_sales WHERE event_id = 1 AND seat = 'A1') THEN
    PERFORM pg_sleep(1);   -- the app doing other work between the check and the insert
    INSERT INTO seat_sales (event_id, seat, buyer) VALUES (1, 'A1', current_setting('lab.buyer'));
    RAISE NOTICE '% got seat A1', current_setting('lab.buyer');
  ELSE
    RAISE NOTICE '% was told: sold out', current_setting('lab.buyer');
  END IF;
END $$;
