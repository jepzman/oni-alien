SET max_parallel_workers_per_gather = 0;      -- keep the plans small for reading
EXPLAIN SELECT t.id, t.seat_id
FROM orders o JOIN tickets t ON t.order_id = o.id
WHERE o.fan_id = 4242;

EXPLAIN (ANALYZE, BUFFERS)
SELECT t.id, t.seat_id
FROM orders o JOIN tickets t ON t.order_id = o.id
WHERE o.fan_id = 4242;
