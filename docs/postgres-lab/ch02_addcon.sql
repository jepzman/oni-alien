DROP TABLE IF EXISTS seat_sales_naive;
CREATE TABLE seat_sales_naive (event_id int NOT NULL, seat text NOT NULL, buyer text NOT NULL);
INSERT INTO seat_sales_naive VALUES (1, 'A1', 'Ana'), (1, 'A1', 'Bruno'), (1, 'A2', 'Carla');
ALTER TABLE seat_sales_naive ADD CONSTRAINT naive_one_buyer_per_seat UNIQUE (event_id, seat);
SELECT event_id, seat, count(*) AS buyers FROM seat_sales_naive GROUP BY event_id, seat HAVING count(*) > 1;
