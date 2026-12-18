\pset pager off
\echo == 1. two databases are two worlds: no cross-database query
SELECT count(*) FROM stagedoor_payments.public.payments;
\echo == 2. so no join, no foreign key and no transaction spans them
\c stagedoor_payments
SELECT count(*) FROM stagedoor.public.orders;
\c stagedoor
\echo == 3. two-phase commit is the textbook answer, and it is off by default
SHOW max_prepared_transactions;
BEGIN;
PREPARE TRANSACTION 'x';
ROLLBACK;
\echo == 4. postgres_fdw: read the other database as foreign tables (for reports, not for consistency)
CREATE EXTENSION IF NOT EXISTS postgres_fdw;
DROP SERVER IF EXISTS pay_srv CASCADE;
CREATE SERVER pay_srv FOREIGN DATA WRAPPER postgres_fdw OPTIONS (host '/tmp', port '5433', dbname 'stagedoor_payments');
CREATE USER MAPPING FOR CURRENT_USER SERVER pay_srv OPTIONS (user 'postgres');
CREATE SCHEMA IF NOT EXISTS pay;
IMPORT FOREIGN SCHEMA public LIMIT TO (payments) FROM SERVER pay_srv INTO pay;
SELECT o.id AS order_id, o.total, p.amount, p.status
FROM orders o JOIN pay.payments p ON p.order_id = o.id
WHERE o.id BETWEEN 10 AND 13 ORDER BY o.id;
\echo -- what the foreign table asks the other database to do
EXPLAIN (VERBOSE, COSTS OFF) SELECT sum(amount) FROM pay.payments WHERE status = 'captured';
EXPLAIN (ANALYZE, VERBOSE, COSTS OFF, TIMING OFF) SELECT o.id FROM orders o JOIN pay.payments p ON p.order_id = o.id WHERE o.id BETWEEN 10 AND 13;
DROP SCHEMA pay CASCADE;
DROP SERVER pay_srv CASCADE;
