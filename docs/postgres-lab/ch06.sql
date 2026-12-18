SET max_parallel_workers_per_gather = 0;
CREATE INDEX orders_fan_id_idx ON orders (fan_id);
CREATE INDEX tickets_order_id_idx ON tickets (order_id);
SELECT relname, pg_size_pretty(pg_relation_size(oid)) AS size FROM pg_class WHERE relname IN ('orders_fan_id_idx','tickets_order_id_idx','orders','tickets') ORDER BY relname;

EXPLAIN (ANALYZE, BUFFERS)
SELECT t.id, t.seat_id
FROM orders o JOIN tickets t ON t.order_id = o.id
WHERE o.fan_id = 4242;
