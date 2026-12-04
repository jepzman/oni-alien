# Wraparound: what holds back the freeze horizon, and what freezing does. (The real limit is 2 billion transactions: not reachable in a lab.)
echo "== 1. the oldest unfrozen transaction, per table (top 3)"
psql -X <<'SQL'
SELECT c.relname, age(c.relfrozenxid) AS xid_age
FROM pg_class c WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace ORDER BY 2 DESC LIMIT 3;
SQL
echo "== 2. what can hold the horizon back: a session with an old snapshot, a slot, a replica with feedback"
( printf 'BEGIN ISOLATION LEVEL REPEATABLE READ;\nSELECT count(*) FROM venues;\n\\! sleep 8\n' | psql -q > /dev/null 2>&1 ) &
sleep 1
psql -X <<'SQL'
SELECT 'open transaction' AS holder, pid::text AS id, age(backend_xmin) AS xmin_age FROM pg_stat_activity WHERE backend_xmin IS NOT NULL AND pid <> pg_backend_pid()
UNION ALL SELECT 'replication slot', slot_name, age(xmin) FROM pg_replication_slots WHERE xmin IS NOT NULL
UNION ALL SELECT 'prepared transaction', gid, age(transaction) FROM pg_prepared_xacts;
SQL
wait
echo "== 3. freezing resets a table's age"
psql -qAtc "select 'tickets xid_age before: '||age(relfrozenxid) from pg_class where relname='tickets'"
TIMEFORMAT="   VACUUM (FREEZE) tickets took %R s"; time psql -qc "VACUUM (FREEZE) tickets"
psql -qAtc "select 'tickets xid_age after:  '||age(relfrozenxid) from pg_class where relname='tickets'"
echo "== 4. the settings that decide when autovacuum freezes, and when the server starts refusing"
psql -Atc "select name||' = '||setting from pg_settings where name in ('autovacuum_freeze_max_age','vacuum_freeze_min_age','vacuum_failsafe_age')"
