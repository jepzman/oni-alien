SET max_parallel_workers_per_gather = 0;

\echo === 1. multicolumn: the equality column first, then the range or sort column
CREATE INDEX orders_event_created_idx ON orders (event_id, created_at);

\echo === 2. partial: index only the rows you ask for
CREATE INDEX tickets_event_all_idx ON tickets (event_id);
CREATE INDEX tickets_event_cancelled_idx ON tickets (event_id) WHERE status = 'cancelled';
SELECT relname, pg_size_pretty(pg_relation_size(oid)) AS size FROM pg_class WHERE relname LIKE 'tickets_event_%' ORDER BY relname;

\echo === 3. expression: the index must match the expression
EXPLAIN (COSTS OFF) SELECT id FROM fans WHERE lower(email) = 'fan777@example.org';
EXPLAIN (COSTS OFF) SELECT id FROM fans WHERE email = 'fan777@example.org';

\echo === 4. covering: an index-only scan needs a vacuumed table
CREATE INDEX tickets_event_cover_idx ON tickets (event_id) INCLUDE (seat_id);
VACUUM tickets;
EXPLAIN (ANALYZE, COSTS OFF, TIMING OFF, SUMMARY OFF) SELECT seat_id FROM tickets WHERE event_id = 500;
