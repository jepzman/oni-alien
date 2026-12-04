\pset pager off
\pset format aligned
WITH checks(area, chk, status, detail) AS (
  -- Backups and recovery (Chapters 13, 14)
  SELECT 'backup', 'WAL archiving on and not failing',
         CASE WHEN current_setting('archive_mode') = 'off' THEN 'FAIL' WHEN a.failed_count > 0 THEN 'WARN' ELSE 'PASS' END,
         'archive_mode=' || current_setting('archive_mode') || ', failed_count=' || a.failed_count FROM pg_stat_archiver a
  UNION ALL SELECT 'backup', 'last restore drill under 90 days old', 'MANUAL', 'cannot be read from SQL: look at the runbook'
  -- Replication (Chapter 15, 24)
  UNION ALL SELECT 'replication', 'no inactive replication slots',
         CASE WHEN count(*) FILTER (WHERE NOT active) > 0 THEN 'FAIL' ELSE 'PASS' END, count(*) || ' slot(s), ' || count(*) FILTER (WHERE NOT active) || ' inactive' FROM pg_replication_slots
  UNION ALL SELECT 'replication', 'slot WAL is capped (max_slot_wal_keep_size)',
         CASE WHEN current_setting('max_slot_wal_keep_size') = '-1' THEN 'WARN' ELSE 'PASS' END, 'max_slot_wal_keep_size=' || current_setting('max_slot_wal_keep_size')
  -- Connections and activity (Chapters 9, 11)
  UNION ALL SELECT 'connections', 'under 80% of max_connections',
         CASE WHEN count(*) * 1.0 / current_setting('max_connections')::int > 0.8 THEN 'FAIL' ELSE 'PASS' END, count(*) || ' of ' || current_setting('max_connections') FROM pg_stat_activity WHERE backend_type = 'client backend'
  UNION ALL SELECT 'connections', 'no transaction open longer than 5 minutes',
         CASE WHEN count(*) > 0 THEN 'WARN' ELSE 'PASS' END, count(*) || ' found' FROM pg_stat_activity WHERE xact_start < clock_timestamp() - interval '5 minutes'
  -- Vacuum and data health (Chapters 10, 24)
  UNION ALL SELECT 'vacuum', 'transaction-id age under 50% of the freeze limit',
         CASE WHEN max(age(datfrozenxid)) > 0.5 * current_setting('autovacuum_freeze_max_age')::int THEN 'FAIL' ELSE 'PASS' END, 'oldest ' || max(age(datfrozenxid)) || ' of ' || current_setting('autovacuum_freeze_max_age') FROM pg_database
  UNION ALL SELECT 'vacuum', 'no table above 30% dead rows',
         CASE WHEN count(*) > 0 THEN 'WARN' ELSE 'PASS' END, coalesce(string_agg(relname, ', '), 'none') FROM pg_stat_user_tables WHERE n_dead_tup > 10000 AND n_dead_tup > 0.3 * (n_live_tup + n_dead_tup)
  UNION ALL SELECT 'schema', 'no invalid indexes',
         CASE WHEN count(*) > 0 THEN 'FAIL' ELSE 'PASS' END, count(*) || ' found' FROM pg_index WHERE NOT indisvalid
  UNION ALL SELECT 'schema', 'every table has a primary key',
         CASE WHEN count(*) > 0 THEN 'WARN' ELSE 'PASS' END, count(*) || ' without: ' || coalesce(left(string_agg(c.relname, ', '), 60), '')
         FROM pg_class c WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace AND NOT EXISTS (SELECT 1 FROM pg_constraint p WHERE p.conrelid = c.oid AND p.contype = 'p')
  UNION ALL SELECT 'schema', 'no large unused index (over 10 MB, never scanned)',
         CASE WHEN count(*) > 0 THEN 'WARN' ELSE 'PASS' END, count(*) || ' found'
         FROM pg_stat_user_indexes i WHERE i.idx_scan = 0 AND pg_relation_size(i.indexrelid) > 10 * 1024 * 1024 AND NOT EXISTS (SELECT 1 FROM pg_index x WHERE x.indexrelid = i.indexrelid AND (x.indisunique OR x.indisprimary))
  -- Settings (Chapter 12)
  UNION ALL SELECT 'settings', 'random_page_cost suits SSD (below 2)',
         CASE WHEN current_setting('random_page_cost')::numeric >= 2 THEN 'WARN' ELSE 'PASS' END, 'random_page_cost=' || current_setting('random_page_cost')
  UNION ALL SELECT 'settings', 'statement_timeout or a per-role equivalent is set',
         CASE WHEN current_setting('statement_timeout') = '0' AND NOT EXISTS (SELECT 1 FROM pg_db_role_setting s WHERE array_to_string(s.setconfig, ',') LIKE '%statement_timeout%') THEN 'WARN' ELSE 'PASS' END,
         'server default ' || current_setting('statement_timeout')
  UNION ALL SELECT 'settings', 'idle_in_transaction_session_timeout is set',
         CASE WHEN current_setting('idle_in_transaction_session_timeout') = '0' AND NOT EXISTS (SELECT 1 FROM pg_db_role_setting s WHERE array_to_string(s.setconfig, ',') LIKE '%idle_in_transaction_session_timeout%') THEN 'WARN' ELSE 'PASS' END,
         'server default ' || current_setting('idle_in_transaction_session_timeout')
  UNION ALL SELECT 'settings', 'slow statements and lock waits are logged',
         CASE WHEN current_setting('log_min_duration_statement') = '-1' OR current_setting('log_lock_waits') = 'off' THEN 'WARN' ELSE 'PASS' END,
         'log_min_duration_statement=' || current_setting('log_min_duration_statement') || ', log_lock_waits=' || current_setting('log_lock_waits')
  UNION ALL SELECT 'settings', 'pg_stat_statements is loaded',
         CASE WHEN current_setting('shared_preload_libraries') LIKE '%pg_stat_statements%' THEN 'PASS' ELSE 'FAIL' END, 'shared_preload_libraries=' || current_setting('shared_preload_libraries')
  UNION ALL SELECT 'settings', 'data checksums on',
         CASE WHEN current_setting('data_checksums') = 'on' THEN 'PASS' ELSE 'WARN' END, 'data_checksums=' || current_setting('data_checksums')
  -- Security (Chapter 16)
  UNION ALL SELECT 'security', 'no "trust" lines in pg_hba.conf',
         CASE WHEN count(*) > 0 THEN 'FAIL' ELSE 'PASS' END, count(*) || ' trust line(s)' FROM pg_hba_file_rules WHERE auth_method = 'trust'
  UNION ALL SELECT 'security', 'TLS enabled',
         CASE WHEN current_setting('ssl') = 'on' THEN 'PASS' ELSE 'WARN' END, 'ssl=' || current_setting('ssl')
  UNION ALL SELECT 'security', 'at most 2 superuser roles',
         CASE WHEN count(*) > 2 THEN 'WARN' ELSE 'PASS' END, count(*) || ' superuser(s)' FROM pg_roles WHERE rolsuper
)
SELECT area, chk AS "check", status, detail FROM checks ORDER BY CASE status WHEN 'FAIL' THEN 1 WHEN 'WARN' THEN 2 WHEN 'MANUAL' THEN 3 ELSE 4 END, area, chk;
