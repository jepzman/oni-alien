SELECT a.application_name AS session, a.state, a.wait_event_type AS waiting,
       (SELECT string_agg(b.application_name, ',') FROM pg_stat_activity b
         WHERE b.pid = ANY (pg_blocking_pids(a.pid))) AS blocked_by,
       left(a.query, 34) AS query
FROM pg_stat_activity a
WHERE a.datname = 'stagedoor' AND a.pid <> pg_backend_pid()
ORDER BY a.backend_start;
