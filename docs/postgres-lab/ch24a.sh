# A runaway query: find it, cancel it politely, then terminate it.
psql -qc "SELECT pg_stat_statements_reset()" >/dev/null
( psql -q -c "SELECT count(*) FROM tickets a JOIN tickets b ON a.id < 3000 AND b.id < 200000 WHERE length(md5(a.id::text || b.id::text)) > 0" > /dev/null 2>&1; echo "   (the runaway's client returned)" ) &
sleep 2
echo "== 1. find it"
psql -X <<'SQL'
SELECT pid, state, clock_timestamp() - query_start AS running_for, wait_event_type, left(query, 55) AS query
FROM pg_stat_activity WHERE backend_type = 'client backend' AND state = 'active' AND pid <> pg_backend_pid() AND query LIKE '%md5%';
SQL
PID=$(psql -Atc "SELECT pid FROM pg_stat_activity WHERE backend_type='client backend' AND state='active' AND query LIKE '%md5%' AND pid <> pg_backend_pid()")
echo "== 2. cancel it: the query stops (psql exits on the error, so this client also disconnects; a pooled connection would stay open)"
psql -Atc "SELECT pg_cancel_backend($PID)"
sleep 1
psql -Atc "SELECT 'backend $PID exists after the cancel: '||count(*) FROM pg_stat_activity WHERE pid = $PID"
wait
echo "== 3. a session that ignores the cancel because it is idle in a transaction: terminate it"
( printf 'BEGIN;\nLOCK TABLE venues IN ACCESS EXCLUSIVE MODE;\n\\! sleep 30\n' | psql -q > /dev/null 2>&1 ) &
sleep 1
PID=$(psql -Atc "SELECT pid FROM pg_stat_activity WHERE state='idle in transaction'")
psql -Atc "SELECT 'cancel returned: '||pg_cancel_backend($PID)"
psql -Atc "SELECT 'still there after cancel: '||count(*)||' ('||string_agg(state,'')||')' FROM pg_stat_activity WHERE pid=$PID"
psql -Atc "SELECT 'terminate returned: '||pg_terminate_backend($PID)"
sleep 1
psql -Atc "SELECT 'still there after terminate: '||count(*) FROM pg_stat_activity WHERE pid=$PID"
psql -Atc "SELECT 'venues readable again: '||count(*) FROM venues"
wait 2>/dev/null
