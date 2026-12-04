-- where does each setting come from, and does changing it need a restart?
SELECT name, setting, unit, context, source
FROM pg_settings
WHERE name IN ('max_connections','shared_buffers','work_mem','random_page_cost',
               'maintenance_work_mem','checkpoint_timeout','max_wal_size','idle_in_transaction_session_timeout')
ORDER BY context, name;

SELECT context, count(*) FROM pg_settings GROUP BY 1 ORDER BY 2 DESC;
