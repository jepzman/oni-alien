# Orders and payments in two databases: what a crash between the two writes does, and the outbox that fixes it.
M="psql -d stagedoor -Atc"; PAY="psql -d stagedoor_payments -Atc"
$PAY "truncate payments restart identity" >/dev/null
$M "truncate outbox restart identity" >/dev/null
echo "== 1. the naive way: commit the order, then call payments; the process dies in between"
FAN=$($M "select id from fans limit 1"); EV=$($M "select id from events limit 1")
ORDER_ID=$($M "insert into orders(fan_id, event_id, status, total) values ($FAN, $EV, 'pending', 80.00) returning id" | head -1)
echo "   order $ORDER_ID committed in the ticketing database. (crash)   payments rows: $($PAY "select count(*) from payments where order_id=$ORDER_ID")"
echo "   -> a pending order nobody will ever charge, and no row anywhere says so"
echo "== 2. with an outbox: the order and the intent to charge commit together"
$M "begin; insert into orders(fan_id, event_id, status, total) values ($FAN, $EV, 'pending', 80.00); insert into outbox(order_id, amount, idempotency_key) select currval(pg_get_serial_sequence('orders','id')), 80.00, 'order-'||currval(pg_get_serial_sequence('orders','id')); commit;" >/dev/null
$M "select 'outbox rows waiting: '||count(*) from outbox where sent_at is null"
echo "== 3. the worker sends them, and crashes after the payment but before marking sent; it runs again"
worker() {
  $M "select order_id||'|'||amount||'|'||idempotency_key from outbox where sent_at is null order by id" | while IFS='|' read o a k; do
    $PAY "insert into payments(order_id, amount, idempotency_key) values ($o, $a, '$k') on conflict (idempotency_key) do nothing returning 'charged order '||order_id" | grep -v '^INSERT' || echo "   payment for order $o already exists, not charged again"
    [ "$1" = crash ] && { echo "   (worker crashes before marking the row sent)"; return; }
    $M "update outbox set sent_at = now() where idempotency_key = '$k'" >/dev/null
  done
}
worker crash
echo "   -- the retry:"
worker ok
$PAY "select 'payments rows for the order: '||count(*) from payments where idempotency_key like 'order-%'"
$M "select 'outbox rows still waiting: '||count(*) from outbox where sent_at is null"
echo "== 4. the safety net: the same request twice cannot charge twice"
$PAY "insert into payments(order_id, amount, idempotency_key) values (1, 80, 'order-dup')" >/dev/null
$PAY "insert into payments(order_id, amount, idempotency_key) values (1, 80, 'order-dup')" 2>&1 | head -2
