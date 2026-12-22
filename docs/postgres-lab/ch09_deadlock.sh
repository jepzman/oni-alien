#!/bin/bash
psql -q -f lab/ch09_deadlock_setup.sql 2>&1 | grep -v NOTICE
psql -q -f lab/ch09_deadlock_ab.sql 2>&1 | sed 's/^/[Ana]   /' &
psql -q -f lab/ch09_deadlock_ba.sql 2>&1 | sed 's/^/[Bruno] /' &
wait
psql -c "SELECT * FROM holds_demo ORDER BY seat"
