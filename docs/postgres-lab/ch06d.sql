SELECT relname AS "table", indexrelname AS index, idx_scan AS scans, pg_size_pretty(pg_relation_size(indexrelid)) AS size
FROM pg_stat_user_indexes
WHERE relname IN ('orders', 'tickets')
ORDER BY pg_relation_size(indexrelid) DESC;
