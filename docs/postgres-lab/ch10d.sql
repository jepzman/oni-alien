SELECT name, setting FROM pg_settings
WHERE name IN ('autovacuum', 'autovacuum_vacuum_threshold', 'autovacuum_vacuum_scale_factor', 'autovacuum_naptime', 'autovacuum_vacuum_cost_limit', 'autovacuum_max_workers', 'autovacuum_freeze_max_age') ORDER BY name;

SELECT s.relname, c.reltuples::bigint AS rows,
       50 + 0.2 * c.reltuples::bigint AS dead_rows_before_autovacuum
FROM pg_stat_user_tables s JOIN pg_class c ON c.oid = s.relid WHERE s.relname IN ('tickets', 'orders', 'fans');

SELECT datname, age(datfrozenxid) AS xid_age,
       round(100.0 * age(datfrozenxid) / 2000000000, 3) AS pct_of_wraparound_limit
FROM pg_database WHERE datname = 'stagedoor';
