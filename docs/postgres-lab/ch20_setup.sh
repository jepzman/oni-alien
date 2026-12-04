# a payments database beside the ticketing one, in the same cluster
psql -qc "DROP DATABASE IF EXISTS stagedoor_payments" 2>/dev/null
psql -qc "CREATE DATABASE stagedoor_payments"
psql -q -d stagedoor_payments <<'SQL'
CREATE TABLE payments (
  id              bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  order_id        bigint NOT NULL,            -- an order in the ticketing database: no foreign key is possible
  amount          numeric(10,2) NOT NULL CHECK (amount > 0),
  idempotency_key text NOT NULL UNIQUE,       -- the same request twice is one charge
  status          text NOT NULL DEFAULT 'captured',
  created_at      timestamptz NOT NULL DEFAULT now()
);
SQL
psql -q -d stagedoor <<'SQL'
DROP TABLE IF EXISTS outbox;
CREATE TABLE outbox (
  id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  order_id bigint NOT NULL, amount numeric(10,2) NOT NULL,
  idempotency_key text NOT NULL UNIQUE,
  sent_at timestamptz
);
SQL
psql -Atc "select datname from pg_database where datname like 'stagedoor%' order by 1"
# seed 100,000 payments for orders that exist in the ticketing database (copied through a file: the databases cannot see each other)
psql -d stagedoor -c "\copy (select id, total, 'seed-'||id from orders where id <= 100000) to '/var/tmp/pglab/out/ch20_seed.csv' csv"
psql -d stagedoor_payments -c "\copy payments(order_id, amount, idempotency_key) from '/var/tmp/pglab/out/ch20_seed.csv' csv"
psql -d stagedoor_payments -Atc "select 'payments seeded: '||count(*) from payments"
