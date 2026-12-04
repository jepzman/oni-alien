ALTER SYSTEM RESET random_page_cost; ALTER SYSTEM RESET log_min_duration_statement; ALTER SYSTEM RESET log_lock_waits; ALTER SYSTEM RESET max_slot_wal_keep_size;
SELECT pg_reload_conf();
ALTER DATABASE stagedoor RESET statement_timeout; ALTER DATABASE stagedoor RESET idle_in_transaction_session_timeout;
