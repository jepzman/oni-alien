SET max_parallel_workers_per_gather = 0;
DROP TABLE IF EXISTS tickets_copy;
CREATE TABLE tickets_copy AS SELECT * FROM tickets;

EXPLAIN SELECT * FROM tickets_copy WHERE status = 'cancelled';

ANALYZE tickets_copy;
EXPLAIN SELECT * FROM tickets_copy WHERE status = 'cancelled';
SELECT most_common_vals, most_common_freqs FROM pg_stats WHERE tablename = 'tickets_copy' AND attname = 'status';
