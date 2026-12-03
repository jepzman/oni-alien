#!/bin/bash
# one client, four separate statements through the pooler, while other clients keep the pool busy
pgbench -h 127.0.0.1 -p 6432 -c 30 -j 2 -T 4 -n -f lab/ch11_tickets.sql > /dev/null 2>&1 &
sleep 1
for i in 1 2 3 4; do psql -h 127.0.0.1 -p 6432 -Atc "SELECT pg_backend_pid()"; done | tr '\n' ' '; echo "<- the same client, four statements"
wait
