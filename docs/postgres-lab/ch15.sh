# Streaming replication, lag, and a promotion. Run as the postgres user.
P=/var/tmp/pglab/replica; TIMEFORMAT="%R s"
pg_ctl -D $P stop -m fast >/dev/null 2>&1; rm -rf $P
psql -qc "select pg_drop_replication_slot('replica1')" >/dev/null 2>&1
psql -qc "select pg_create_physical_replication_slot('replica1')"
echo "--- 1. build the replica from the primary"
time pg_basebackup -D $P -Fp -X stream -R -S replica1 -c fast
echo "written by -R into postgresql.auto.conf:"; grep -oE "^primary_slot_name = .*|primary_conninfo = 'user=[a-z]*|host=''/tmp'' port=[0-9]*" $P/postgresql.auto.conf; ls $P/standby.signal
pg_ctl -D $P -o "-p 5435 -k /tmp" -l /var/tmp/pglab/replica.log start -w | tail -1
echo "--- 2. primary's view"
psql -Atc "select state||', '||sync_state from pg_stat_replication"
echo "--- 3. the replica is read-only"
psql -p 5435 -Atc "select 'in recovery: '||pg_is_in_recovery()"
psql -p 5435 -c "create table nope(x int)" 2>&1
echo "--- 4. lag under write load"
psql -qc "create table if not exists repl_load(id bigserial, pad text)"
psql -qc "truncate repl_load"
psql -qc "insert into repl_load(pad) select repeat('x',200) from generate_series(1,2000000)" &
sleep 1.5
psql -Atc "select 'primary sent '||pg_size_pretty(pg_wal_lsn_diff(sent_lsn,replay_lsn))||' ahead of the replica replay, replay_lag '||coalesce(replay_lag::text,'null') from pg_stat_replication"
wait
sleep 2
psql -Atc "select 'after catch-up: '||pg_wal_lsn_diff(pg_current_wal_lsn(),replay_lsn)||' bytes behind' from pg_stat_replication"
psql -p 5435 -Atc "select 'rows visible on replica: '||count(*) from repl_load"
echo "--- 5. a long query on the replica versus replay"
psql -p 5435 -Atc "show max_standby_streaming_delay; show hot_standby_feedback"
echo "--- 6. failover: promote the replica"
time psql -p 5435 -Atc "select pg_promote(wait => true)"
psql -p 5435 -Atc "select 'in recovery: '||pg_is_in_recovery()"
psql -p 5435 -c "create table now_writable(x int)" 
echo "--- 7. the old primary does not know it was replaced"
psql -Atc "select 'old primary in recovery: '||pg_is_in_recovery()"
psql -p 5435 -Atc "select 'promoted server writes WAL file '||pg_walfile_name(pg_current_wal_lsn())"
psql -Atc "select 'old primary writes WAL file     '||pg_walfile_name(pg_current_wal_lsn())"
pg_ctl -D $P stop -m fast | tail -1
psql -qc "select pg_drop_replication_slot('replica1')" >/dev/null
psql -qc "drop table repl_load"
