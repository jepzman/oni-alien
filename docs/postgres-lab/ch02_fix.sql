DELETE FROM seat_sales;
ALTER TABLE seat_sales ADD CONSTRAINT one_buyer_per_seat UNIQUE (event_id, seat);
