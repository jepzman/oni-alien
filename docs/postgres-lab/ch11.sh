#!/bin/bash
# the on-sale: many clients all asking for their tickets
Q="-n -j 4 -T 6 -f lab/ch11_tickets.sql"
echo "=== 1. 150 clients straight at PostgreSQL (max_connections = 100)"
pgbench -c 150 $Q 2>&1 | grep -E "FATAL|too many|number of failed|tps" | sort | uniq -c | head -4
echo
echo "=== 2. 20 clients straight at PostgreSQL"
pgbench -c 20 $Q 2>&1 | grep -E "tps|latency average"
echo
echo "=== 3. 150 clients through PgBouncer (20 server connections)"
pgbench -h 127.0.0.1 -p 6432 -c 150 $Q 2>&1 | grep -E "tps|latency average|failed"
echo
echo "=== 4. 400 clients through PgBouncer"
( sleep 3; psql -h /tmp -p 6432 -d pgbouncer -At -F' ' -c "SHOW POOLS" | awk '$1 == "stagedoor" { print "in the pool at second 3: " $3 " clients running, " $4 " clients waiting, " $7 " server connections busy" }' ) &
pgbench -h 127.0.0.1 -p 6432 -c 400 $Q 2>&1 | grep -E "tps|latency average|failed"
wait
echo
echo "=== 5. how many PostgreSQL processes were there at the peak? (400 clients, pooled)"
( sleep 3; psql -Atc "SELECT count(*) || ' server connections' FROM pg_stat_activity WHERE datname = 'stagedoor' AND backend_type = 'client backend'" ) &
pgbench -h 127.0.0.1 -p 6432 -c 400 $Q > /dev/null 2>&1
wait
