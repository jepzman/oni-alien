# Repair production from the restored copy: only the rows that were deleted.
R=/var/tmp/pglab/restore; B=/var/tmp/pglab/backup
pg_ctl -D $R -o "-p 5434 -k /tmp" -l $B/restore2.log start -w >/dev/null
psql -Atc "select 'production now:  '||count(*)||' tickets, event 1 has '||count(*) filter (where event_id=1) from tickets"
psql -p 5434 -Atc "select 'restored copy:  '||count(*)||' tickets, event 1 has '||count(*) filter (where event_id=1) from tickets"
psql -p 5434 -c "\copy (select * from tickets where event_id = 1) to '$B/event1_tickets.csv' csv"
psql -c "\copy tickets from '$B/event1_tickets.csv' csv"
psql -Atc "select 'production after repair: '||count(*)||' tickets, event 1 has '||count(*) filter (where event_id=1) from tickets"
pg_ctl -D $R stop -m fast | tail -1
