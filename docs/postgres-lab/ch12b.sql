\pset pager off
-- reloadable setting: ALTER SYSTEM + reload
ALTER SYSTEM SET checkpoint_timeout = '15min';
SELECT pg_reload_conf();
SELECT pg_sleep(0.5);
SELECT name, setting, unit, pending_restart FROM pg_settings WHERE name='checkpoint_timeout';

-- restart-only setting: written, but not applied
ALTER SYSTEM SET shared_buffers = '256MB';
SELECT pg_reload_conf();
SELECT pg_sleep(0.5);
SELECT name, setting, unit, pending_restart FROM pg_settings WHERE name='shared_buffers';

-- where did it come from?
SELECT name, setting, applied, error FROM pg_file_settings WHERE name IN ('shared_buffers','checkpoint_timeout') ORDER BY seqno;

-- undo
ALTER SYSTEM RESET checkpoint_timeout;
ALTER SYSTEM RESET shared_buffers;
SELECT pg_reload_conf();

-- per-role setting
CREATE ROLE reporting_ro LOGIN;
ALTER ROLE reporting_ro SET work_mem = '128MB';
ALTER ROLE reporting_ro SET statement_timeout = '60s';
ALTER ROLE reporting_ro IN DATABASE stagedoor SET idle_in_transaction_session_timeout = '30s';
SELECT coalesce(r.rolname,'(all roles)') AS role, coalesce(d.datname,'(all dbs)') AS db, s.setconfig
FROM pg_db_role_setting s LEFT JOIN pg_roles r ON r.oid=s.setrole LEFT JOIN pg_database d ON d.oid=s.setdatabase;
