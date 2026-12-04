\pset pager off
\echo '--- 1. connections: how full, and doing what'
SELECT state, count(*), round(100.0 * count(*) / current_setting('max_connections')::int, 1) AS pct_of_max
FROM pg_stat_activity WHERE backend_type = 'client backend' GROUP BY state ORDER BY 2 DESC;
\echo '--- 2. transactions open longest (the ones that hold back vacuum and locks)'
SELECT pid, state, clock_timestamp() - xact_start AS open_for, left(query, 40) AS last_query
FROM pg_stat_activity WHERE xact_start IS NOT NULL AND pid <> pg_backend_pid()
  AND clock_timestamp() - xact_start > interval '2 seconds' ORDER BY xact_start LIMIT 3;
\echo '--- 3. who is waiting for whom'
SELECT a.pid AS waiting_pid, pg_blocking_pids(a.pid) AS blocked_by, a.wait_event_type, clock_timestamp() - a.query_start AS waiting_for, left(a.query, 38) AS query
FROM pg_stat_activity a WHERE cardinality(pg_blocking_pids(a.pid)) > 0;
\echo '--- 4. the database in numbers (cumulative since stats reset)'
SELECT datname, xact_commit, xact_rollback, deadlocks, temp_files, pg_size_pretty(temp_bytes) AS temp_bytes,
       round(100.0 * blks_hit / nullif(blks_hit + blks_read, 0), 2) AS cache_hit_pct
FROM pg_stat_database WHERE datname = 'stagedoor';
\echo '--- 5. tables with the most dead rows'
SELECT relname, n_live_tup, n_dead_tup, round(100.0 * n_dead_tup / nullif(n_live_tup + n_dead_tup, 0), 1) AS dead_pct,
       coalesce(to_char(last_autovacuum, 'HH24:MI:SS'), 'never') AS last_autovacuum
FROM pg_stat_user_tables ORDER BY n_dead_tup DESC LIMIT 3;
\echo '--- 6. how far from transaction-id wraparound'
SELECT datname, age(datfrozenxid) AS xid_age,
       round(100.0 * age(datfrozenxid) / current_setting('autovacuum_freeze_max_age')::int, 1) AS pct_of_freeze_max_age
FROM pg_database WHERE datname = 'stagedoor';
\echo '--- 7. replication slots and the archiver'
SELECT coalesce((SELECT string_agg(slot_name || ' active=' || active || ' retained=' || pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)), '; ') FROM pg_replication_slots), '(no slots)') AS slots;
SELECT archived_count, failed_count, coalesce(to_char(last_failed_time, 'HH24:MI:SS'), 'never') AS last_failed FROM pg_stat_archiver;
\echo '--- 8. the queries that cost the most in total'
SELECT calls, round(total_exec_time::numeric) AS total_ms, round(mean_exec_time::numeric, 3) AS mean_ms, left(regexp_replace(query, '\s+', ' ', 'g'), 50) AS query
FROM pg_stat_statements WHERE dbid = (SELECT oid FROM pg_database WHERE datname = 'stagedoor') AND query NOT LIKE '%pg_stat%' ORDER BY total_exec_time DESC LIMIT 3;
