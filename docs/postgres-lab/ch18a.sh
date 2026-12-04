# pg_upgrade rehearsal on a copy: --check, copy mode, link mode, statistics after the upgrade.
# NOTE: only PostgreSQL 16 is installed here, so this upgrades 16 -> 16. The mechanics are the same across majors.
U=/var/tmp/pglab/upg; BIN=/usr/lib/postgresql/16/bin; TIMEFORMAT="%R s"
rm -rf $U/old $U/new_copy $U/new_link; mkdir -p $U/work; cd $U/work
LC=$(psql -Atc "select datcollate from pg_database where datname='stagedoor'")
echo "== 0. the 'old' cluster is a base backup of production, started once and stopped cleanly"
pg_basebackup -D $U/old -X stream -c fast
printf "port = 5441\narchive_mode = off\nunix_socket_directories = '/tmp'\n" >> $U/old/postgresql.auto.conf
pg_ctl -D $U/old -l $U/old.log start -w >/dev/null; pg_ctl -D $U/old stop -m fast >/dev/null
du -sm $U/old | awk '{print "old cluster: "$1" MB"}'
for m in copy link; do
  initdb -D $U/new_$m --locale=$LC -A trust >/dev/null
  echo "== $m mode: pg_upgrade --check, then the upgrade"
  $BIN/pg_upgrade -b $BIN -B $BIN -d $U/old -D $U/new_$m -p 5441 -P 5442 -s /tmp --check 2>&1 | tail -1
  time $BIN/pg_upgrade -b $BIN -B $BIN -d $U/old -D $U/new_$m -p 5441 -P 5442 -s /tmp $( [ $m = link ] && echo --link ) > $U/upgrade_$m.log 2>&1
  grep -E 'Upgrade Complete' $U/upgrade_$m.log
done
echo "== disk used by the two new clusters (du counts hard-linked files once)"
du -sm $U/old $U/new_copy $U/new_link | sed "s#$U/##"
F=$(psql -Atc "select pg_relation_filepath('tickets')" | sed 's#.*/##')
echo "link count of tickets' file in new_link: $(stat -c %h $U/new_link/base/*/$F | head -1) (2 = shared with the old cluster)"
echo "== start the upgraded (link) cluster and look"
printf "port = 5442\nunix_socket_directories = '/tmp'\n" >> $U/new_link/postgresql.auto.conf
pg_ctl -D $U/new_link -l $U/new.log start -w >/dev/null
psql -p 5442 -d stagedoor -Atc "select 'tickets: '||count(*) from tickets"
psql -p 5442 -d stagedoor -Atc "select 'planner statistics rows for public tables: '||count(*) from pg_stats where schemaname='public'"
echo "-- vacuumdb --analyze-in-stages"
time vacuumdb -p 5442 -d stagedoor --analyze-in-stages -q
psql -p 5442 -d stagedoor -Atc "select 'planner statistics rows for public tables: '||count(*) from pg_stats where schemaname='public'"
pg_ctl -D $U/new_link stop -m fast >/dev/null
