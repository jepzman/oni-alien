# Logical backup: dump, restore, compare. Run as the postgres user.
TIMEFORMAT="%R s"
B=/var/tmp/pglab/backup
rm -rf $B/dump_dir $B/stagedoor.dump; psql -qc "DROP DATABASE IF EXISTS stagedoor_copy"
echo "--- pg_dump custom format"
time pg_dump -Fc -d stagedoor -f $B/stagedoor.dump
ls -l $B/stagedoor.dump | awk '{printf "%.0f MB\n", $5/1048576}'
echo "--- pg_restore, one job"
psql -qc "CREATE DATABASE stagedoor_copy"
time pg_restore -d stagedoor_copy $B/stagedoor.dump
echo "--- pg_restore, four jobs"
psql -qc "DROP DATABASE stagedoor_copy"; psql -qc "CREATE DATABASE stagedoor_copy"
time pg_restore -j 4 -d stagedoor_copy $B/stagedoor.dump
echo "--- compare"
for d in stagedoor stagedoor_copy; do echo -n "$d: "; psql -d $d -Atc "select (select count(*) from tickets)||' tickets, '||(select count(*) from orders)||' orders'"; done
psql -d stagedoor_copy -Atc "select 'indexes on tickets: '||count(*) from pg_indexes where tablename='tickets'"
echo "--- roles are not in a database dump; they come from pg_dumpall"
pg_dumpall --globals-only | grep -c "^CREATE ROLE"
psql -qc "DROP DATABASE stagedoor_copy"
