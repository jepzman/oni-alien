SET max_parallel_workers_per_gather = 0;
\echo === 3. counting
EXPLAIN (ANALYZE, COSTS OFF, SUMMARY OFF) SELECT count(*) FROM tickets;
SELECT reltuples::bigint AS estimated_rows FROM pg_class WHERE relname = 'tickets';
SELECT count(*) AS exact_rows FROM tickets;

\echo === 4. a report: sold per event with a running total per venue
SELECT v.name, e.title, e.starts_at::date AS day, count(*) AS sold,
       sum(count(*)) OVER (PARTITION BY v.id ORDER BY e.starts_at) AS venue_running_total
FROM tickets t
JOIN events e ON e.id = t.event_id
JOIN venues v ON v.id = e.venue_id
WHERE v.id = 7 AND t.status <> 'cancelled'
GROUP BY v.id, v.name, e.id, e.title, e.starts_at
ORDER BY e.starts_at
LIMIT 4;

\echo === 5. a materialized view: compute once, read many times
CREATE MATERIALIZED VIEW daily_sales AS
  SELECT e.venue_id, t.created_at::date AS day, count(*) AS tickets, sum(t.price) AS revenue
  FROM tickets t JOIN events e ON e.id = t.event_id
  WHERE t.status <> 'cancelled'
  GROUP BY e.venue_id, t.created_at::date;
CREATE UNIQUE INDEX daily_sales_pk ON daily_sales (venue_id, day);
SELECT count(*) AS rows_in_view FROM daily_sales;
\timing on
SELECT sum(revenue) FROM daily_sales WHERE venue_id = 7;
REFRESH MATERIALIZED VIEW CONCURRENTLY daily_sales;
