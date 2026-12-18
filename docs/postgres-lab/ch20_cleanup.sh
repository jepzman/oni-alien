psql -qc "DROP DATABASE IF EXISTS stagedoor_payments"
psql -qd stagedoor -c "DROP TABLE IF EXISTS outbox; DELETE FROM orders WHERE id > 1019157"
