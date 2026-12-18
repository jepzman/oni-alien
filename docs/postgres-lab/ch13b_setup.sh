# turn on continuous WAL archiving (archive_mode needs a restart)
psql -qc "ALTER SYSTEM SET archive_mode = on"
psql -qc "ALTER SYSTEM SET archive_command = 'test ! -f /var/tmp/pglab/archive/%f && cp %p /var/tmp/pglab/archive/%f'"
pg_ctl -D $PGDATA -l /var/tmp/pglab/server.log restart -w | tail -1
psql -Atc "select name||' = '||setting from pg_settings where name in ('archive_mode','archive_command')"
