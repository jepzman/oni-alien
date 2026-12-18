\set oid random(1, 1000000)
SELECT id, seat_id FROM tickets WHERE order_id = :oid;
