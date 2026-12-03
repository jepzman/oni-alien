# Point-in-time recovery drill. Run as the postgres user.
B=/var/tmp/pglab/backup; R=/var/tmp/pglab/restore
TIMEFORMAT="%R s"
rm -rf $B/base $R; 
echo "--- 1. base backup"
time pg_basebackup -D $B/base -Fp -X stream -c fast
du -sm $B/base | awk '{print $1" MB"}'
echo "--- 2. life goes on, then a mistake"
psql -Atc "select 'tickets before: '||count(*) from tickets"
psql -qc "create table if not exists drill_marker(note text, at timestamptz default now())"
psql -qc "insert into drill_marker(note) values ('good data written after the backup')"
sleep 2
T=$(psql -Atc "select to_char(now(),'YYYY-MM-DD HH24:MI:SS.US TZH')")
echo "recovery target (just before the mistake): $T"
sleep 2
psql -Atc "with d as (delete from tickets where event_id = 1 returning 1) select 'accidentally deleted: '||count(*) from d"
psql -Atc "select 'tickets after the mistake: '||count(*) from tickets"
psql -qc "select pg_switch_wal()" >/dev/null; sleep 2
echo "--- 3. restore the base backup and replay WAL up to the target"
mkdir -m 700 $R; 
time cp -a $B/base/. $R/
cat >> $R/postgresql.auto.conf <<CONF
port = 5434
restore_command = 'cp /var/tmp/pglab/archive/%f %p'
recovery_target_time = '$T'
recovery_target_action = 'promote'
archive_mode = off
CONF
touch $R/recovery.signal
time pg_ctl -D $R -o "-k /tmp" -l $B/restore.log start -w | tail -1
echo "--- 4. check the restored copy"
psql -p 5434 -Atc "select 'tickets in restored copy: '||count(*) from tickets"
psql -p 5434 -Atc "select 'marker: '||note from drill_marker"
psql -p 5434 -Atc "select 'in recovery: '||pg_is_in_recovery()"
grep -E "recovery stopping|redo done|recovery ended|archive recovery complete" $B/restore.log | sed 's/^[0-9-]* [0-9:.]* [A-Z]* \[[0-9]*\] //'
pg_ctl -D $R stop -m fast | tail -1
