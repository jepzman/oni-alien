# Replication lag and slots: an abandoned slot makes the primary keep WAL. Find it, measure it, drop it.
psql -qAtc "select pg_drop_replication_slot('forgotten') from pg_replication_slots where slot_name='forgotten'" >/dev/null
psql -qAtc "select pg_create_physical_replication_slot('forgotten', true)" >/dev/null
echo "== 1. a slot created for a replica that never connected; the primary now keeps WAL for it"
psql -qAtc "create table if not exists wal_burn(pad text)"
for i in 1 2 3; do psql -qAtc "insert into wal_burn select repeat('x',200) from generate_series(1,400000); delete from wal_burn; select pg_switch_wal()" >/dev/null; done
echo "== 2. what the monitoring query of chapter 22 shows"
psql -X <<'SQL'
SELECT slot_name, active, wal_status, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) AS retained_wal
FROM pg_replication_slots;
SQL
echo "== 3. the fix, once you are sure nobody needs the slot: drop it, then checkpoint so old segments are removed"
psql -qAtc "select pg_drop_replication_slot('forgotten')" >/dev/null
psql -qAtc "checkpoint"
psql -Atc "select 'WAL the server must keep after the checkpoint and the drop: '||pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), redo_lsn)) from pg_control_checkpoint()"
psql -Atc "select 'slots left: '||count(*) from pg_replication_slots"
psql -qAtc "drop table wal_burn"
