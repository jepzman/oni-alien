# Load test: the "purchase" transaction (one order, one ticket) at increasing client counts.
psql -Atc "select 'start: '||count(*)||' orders, '||pg_size_pretty(pg_total_relation_size('orders')+pg_total_relation_size('tickets'))||' in orders+tickets' from orders"
printf "%-8s %-10s %-12s %-14s\n" clients tps avg_ms wal_per_txn
for c in 1 2 4 8 16 32 64; do
  L0=$(psql -Atc "select pg_current_wal_lsn()")
  OUT=$(pgbench -n -c $c -j 4 -T 10 -f lab/ch23_purchase.sql 2>&1)
  L1=$(psql -Atc "select pg_current_wal_lsn()")
  TPS=$(echo "$OUT" | awk '/^tps/ {print int($3)}'); LAT=$(echo "$OUT" | awk '/latency average/ {print $4}')
  N=$(echo "$OUT" | awk '/number of transactions actually processed/ {print $6}')
  W=$(psql -Atc "select pg_wal_lsn_diff('$L1','$L0')")
  printf "%-8s %-10s %-12s %-14s\n" $c $TPS $LAT "$(( W / N )) bytes"
done
psql -Atc "select 'end: '||count(*)||' orders, '||pg_size_pretty(pg_total_relation_size('orders')+pg_total_relation_size('tickets'))||' in orders+tickets' from orders"
echo "--- clean up the test rows"
psql -qc "DELETE FROM tickets WHERE order_id > 1019157; DELETE FROM orders WHERE id > 1019157"
