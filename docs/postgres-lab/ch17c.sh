# Expand / migrate / contract: timestamp -> timestamptz (as Europe/Lisbon local time) while writes continue.
psql -qX -c "DROP FUNCTION IF EXISTS scans_sync_tz()" 2>/dev/null; psql -qX -f lab/ch17_setup.sql > /dev/null 2>&1
echo "== expand: new column + trigger that keeps it in step"
psql -qX <<'SQL'
SET lock_timeout = '2s';
ALTER TABLE scans ADD COLUMN scanned_at_tz timestamptz;
CREATE FUNCTION scans_sync_tz() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN NEW.scanned_at_tz := NEW.scanned_at AT TIME ZONE 'Europe/Lisbon'; RETURN NEW; END $$;
CREATE TRIGGER scans_sync_tz BEFORE INSERT OR UPDATE OF scanned_at ON scans
  FOR EACH ROW EXECUTE FUNCTION scans_sync_tz();
SQL
echo "== migrate: backfill in batches of 100000 ids, one transaction each, while 2 clients keep inserting"
rm -f /var/tmp/pglab/out/pgb_log*
pgbench -n -c 2 -T 40 -l --log-prefix=/var/tmp/pglab/out/pgb_log -f lab/ch17c_writer.sql > out/ch17c_pgbench.txt 2>&1 &
sleep 1
max=$(psql -Atc "select max(id) from scans"); lo=0; n=0; start=$(date +%s%N)
while [ $lo -lt $max ]; do
  hi=$((lo+100000))
  psql -qX -c "UPDATE scans SET scanned_at_tz = scanned_at AT TIME ZONE 'Europe/Lisbon' WHERE id > $lo AND id <= $hi AND scanned_at_tz IS NULL"
  lo=$hi; n=$((n+1))
done
echo "   $n batches in $(( ($(date +%s%N)-start)/1000000 )) ms"
psql -Atc "select 'rows still NULL: '||count(*) from scans where scanned_at_tz is null"
kill %1 2>/dev/null; wait 2>/dev/null; pkill -f ch17c_writer 2>/dev/null; sleep 1
echo "== what the writers saw (all transactions during the backfill)"
cat out/pgb_log* | awk '{n++; s+=$3; if($3>m)m=$3} END {printf "   %d inserts, average %.2f ms, slowest %.1f ms\n", n, s/n/1000, m/1000}'
echo "== verify before contract"
psql -Atc "select 'mismatches: '||count(*) from scans where scanned_at_tz <> scanned_at AT TIME ZONE 'Europe/Lisbon' or scanned_at_tz is null"
echo "== contract: the swap, in one short transaction"
t0=$(date +%s%N)
psql -qX <<'SQL'
BEGIN;
SET LOCAL lock_timeout = '2s';
DROP TRIGGER scans_sync_tz ON scans;
ALTER TABLE scans DROP COLUMN scanned_at;
ALTER TABLE scans RENAME COLUMN scanned_at_tz TO scanned_at;
ALTER TABLE scans ALTER COLUMN scanned_at SET NOT NULL;
COMMIT;
SQL
echo "   swap held its locks for about $(( ($(date +%s%N)-t0)/1000000 )) ms (includes starting psql)"
psql -Atc "select column_name||' '||data_type from information_schema.columns where table_name='scans' and column_name='scanned_at'"
psql -Atc "select 'dead tuples left behind by the backfill: '||n_dead_tup from pg_stat_user_tables where relname='scans'"
