# put production and the subscriber back as they were before Lab 18b
export PGOPTIONS="-c default_transaction_read_only=off"
psql -qd stagedoor -c "alter database stagedoor reset default_transaction_read_only" 2>/dev/null
psql -p 5443 -d stagedoor -qc "alter subscription up_sub disable" 2>/dev/null
psql -p 5443 -d stagedoor -qc "alter subscription up_sub set (slot_name = none)" 2>/dev/null
psql -p 5443 -d stagedoor -qc "drop subscription if exists up_sub" 2>/dev/null
psql -qd stagedoor -c "select pg_drop_replication_slot('up_sub')" >/dev/null 2>&1
psql -qd stagedoor -c "drop publication if exists up_pub" 2>/dev/null
psql -qd stagedoor -c "drop table if exists lr_noid; alter table fans drop column if exists phone; delete from fans where email like '%.fan%@example.test' or email like 'new.fan@example.test'" 2>/dev/null
psql -p 5443 -d stagedoor -qc "drop table if exists lr_noid" 2>/dev/null
psql -p 5443 -d stagedoor -qc "truncate venues, events, seats, fans, orders, tickets; alter table fans drop column if exists phone" 2>/dev/null
