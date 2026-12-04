# Create three ordinary problems, then ask the monitoring pack what it sees.
psql -qc "SELECT pg_stat_statements_reset()" >/dev/null
# problem 3: a table that took two full rewrites of updates while autovacuum was switched off for it (to keep the demo short)
psql -qc "ALTER TABLE holds_bloat SET (autovacuum_enabled = false)"
psql -qc "UPDATE holds_bloat SET note = 'a'; UPDATE holds_bloat SET note = 'b'; ANALYZE holds_bloat"
pgbench -n -c 8 -T 14 -f lab/ch11_tickets.sql > /dev/null 2>&1 &
# problem 1: a session that opened a transaction, updated a row and went to lunch
( printf 'BEGIN;\nUPDATE venues SET capacity = capacity WHERE id = 1;\n\\! sleep 12\nCOMMIT;\n' | psql -q > /dev/null ) &
sleep 1
# problem 2: a request that wants the same row and is stuck behind it
( psql -q -c "UPDATE venues SET capacity = capacity WHERE id = 1" > /dev/null ) &
sleep 4
echo "(4 seconds into the problem)"
psql -X -f lab/ch22_pack.sql
wait
psql -qc "ALTER TABLE holds_bloat RESET (autovacuum_enabled)"; psql -qc "VACUUM holds_bloat"
