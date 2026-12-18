\set fan random(1, 200000)
\set ev random(1, 1200)
\set seat random(1, 50000)
BEGIN;
INSERT INTO orders (fan_id, event_id, status, total) VALUES (:fan, :ev, 'paid', 50.00) RETURNING id AS oid \gset
INSERT INTO tickets (order_id, event_id, seat_id, price, status) VALUES (:oid, :ev, :seat, 50.00, 'valid') ON CONFLICT DO NOTHING;
COMMIT;
