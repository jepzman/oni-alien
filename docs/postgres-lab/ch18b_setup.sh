# Publisher: wal_level = logical needs a restart. Subscriber: a new empty cluster with the same schema.
U=/var/tmp/pglab/upg
psql -qc "ALTER SYSTEM SET wal_level = logical"
pg_ctl -D $PGDATA -o "-k /tmp" -l /var/tmp/pglab/server.log restart -w > /dev/null
psql -Atc "select 'publisher wal_level = '||setting from pg_settings where name='wal_level'"
pg_ctl -D $U/sub stop -m fast >/dev/null 2>&1; rm -rf $U/sub
initdb -D $U/sub -A trust >/dev/null
printf "port = 5443\nunix_socket_directories = '/tmp'\n" >> $U/sub/postgresql.auto.conf
pg_ctl -D $U/sub -l $U/sub.log start -w >/dev/null
createdb -p 5443 stagedoor
pg_dump -s -d stagedoor -t venues -t events -t seats -t fans -t orders -t tickets | psql -q -o /dev/null -p 5443 -d stagedoor 2>/dev/null
psql -p 5443 -d stagedoor -Atc "select 'subscriber tables: '||count(*) from pg_tables where schemaname='public'"
