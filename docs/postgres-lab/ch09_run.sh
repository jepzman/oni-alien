#!/bin/bash
# usage: ch09_run.sh [lock_timeout]   report (8 s), then a migration, then a checkout query
psql -qc "ALTER TABLE tickets DROP COLUMN IF EXISTS note" 
PGAPPNAME=report    psql -q -f lab/ch09_report.sql > /dev/null &
sleep 1
PGAPPNAME=migration PGOPTIONS="-c lock_timeout=${1:-0}" psql -q -f lab/ch09_migration.sql 2>&1 | sed 's/^/[migration] /' &
sleep 1
PGAPPNAME=checkout  psql -q -f lab/ch09_checkout.sql 2>&1 | grep -E "Time|ERROR" | sed 's/^/[checkout]  /' &
sleep 1
echo "--- three seconds in: who is waiting for whom"
psql -q -f lab/ch09_observe.sql
wait
