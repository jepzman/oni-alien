-- the fixes that need no restart and no change to who can connect
ALTER SYSTEM SET random_page_cost = 1.1;
ALTER SYSTEM SET log_min_duration_statement = 500;
ALTER SYSTEM SET log_lock_waits = on;
ALTER SYSTEM SET max_slot_wal_keep_size = '40GB';
SELECT pg_reload_conf();
ALTER DATABASE stagedoor SET statement_timeout = '30s';
ALTER DATABASE stagedoor SET idle_in_transaction_session_timeout = '30s';
