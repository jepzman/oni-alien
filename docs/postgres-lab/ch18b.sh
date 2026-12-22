# Logical replication as an upgrade path: initial copy, catching up, what it does not carry, and the cutover.
S="psql -p 5443 -d stagedoor -Atc"; P="psql -d stagedoor -Atc"; TIMEFORMAT="%R s"
$P "DROP PUBLICATION IF EXISTS up_pub" >/dev/null
$P "CREATE PUBLICATION up_pub FOR TABLE venues, events, seats, fans, orders, tickets"
echo "== 1. subscribe: the initial copy"
t0=$(date +%s%N)
$S "CREATE SUBSCRIPTION up_sub CONNECTION 'host=/tmp port=5433 dbname=stagedoor' PUBLICATION up_pub" >/dev/null
until [ "$($S "select count(*) from pg_subscription_rel where srsubstate <> 'r'")" = "0" ]; do sleep 0.2; done
echo "   initial copy of 6 tables finished in $(( ($(date +%s%N)-t0)/1000000 )) ms"
$S "select 'tickets on subscriber: '||count(*) from tickets"
echo "== 2. changes made on the primary now flow across"
$P "insert into fans(email,name) values ('new.fan@example.test','New Fan') returning 'inserted fan id '||id"
sleep 1
$S "select 'subscriber sees it: '||count(*) from fans where email='new.fan@example.test'"
echo "== 3. what logical replication does NOT carry: sequences"
echo "   primary  fans_id_seq last_value: $($P "select last_value from fans_id_seq")"
echo "   subscriber fans_id_seq last_value: $($S "select last_value from fans_id_seq")"
echo "== 4. DDL is not replicated either"
$P "alter table fans add column phone text"
$P "insert into fans(email,name,phone) values ('second.fan@example.test','Second Fan','+351000') returning 'inserted fan id '||id"
sleep 2
$S "select 'subscriber has the second fan: '||count(*) from fans where email='second.fan@example.test'"
grep "ERROR" /var/tmp/pglab/upg/sub.log | tail -1 | sed 's/^[0-9-]* [0-9:.]* [A-Z]* \[[0-9]*\] //'
echo "   fix: apply the same DDL on the subscriber first"
$S "alter table fans add column phone text" >/dev/null
sleep 3
$S "select 'after the fix, subscriber has it: '||count(*) from fans where email='second.fan@example.test'"
echo "== 5. a table without a replica identity cannot be updated on the publisher"
$S "create table lr_noid(a int, b int)" >/dev/null
$P "create table lr_noid(a int, b int)"
$P "alter publication up_pub add table lr_noid"
$S "alter subscription up_sub refresh publication" >/dev/null
$P "insert into lr_noid values (1,1)"
$P "update lr_noid set b = 2" 2>&1
$P "alter publication up_pub drop table lr_noid; drop table lr_noid" >/dev/null
echo "== 6. cutover rehearsal: stop writes, wait for zero lag, copy the sequences, switch"
t0=$(date +%s%N)
$P "alter database stagedoor set default_transaction_read_only = on"
$P "select pg_terminate_backend(pid) from pg_stat_activity where datname='stagedoor' and pid <> pg_backend_pid() and backend_type='client backend'" >/dev/null
LSN=$($P "select pg_current_wal_lsn()")
until [ "$($S "select (latest_end_lsn >= '$LSN')::int from pg_stat_subscription where subname='up_sub'")" = "1" ]; do sleep 0.1; done
for seq in $($P "select sequencename from pg_sequences where schemaname='public' and sequencename in ('fans_id_seq','orders_id_seq','tickets_id_seq','events_id_seq','venues_id_seq','seats_id_seq')"); do
  v=$($P "select last_value from $seq"); $S "select setval('$seq', $v)" >/dev/null
done
echo "   writes were paused for $(( ($(date +%s%N)-t0)/1000000 )) ms, then the applications would move to port 5443"
echo "   subscriber fans_id_seq last_value now: $($S "select last_value from fans_id_seq")"
$S "insert into fans(email,name) values ('first.fan.on.new@example.test','On New') returning 'first insert on the subscriber got id '||id"
PGOPTIONS="-c default_transaction_read_only=off" $P "alter database stagedoor reset default_transaction_read_only"
