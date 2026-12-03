#!/bin/bash
psql -qc "VACUUM FULL holds_bloat"
psql -q -f lab/ch10c_sleeper.sql > /dev/null &
sleep 1
psql -qc "UPDATE holds_bloat SET expires_at = expires_at + interval '1 minute'"
echo "--- VACUUM while the old transaction is open"
psql -c "VACUUM (VERBOSE) holds_bloat" 2>&1 | grep -E "tuples:|removable cutoff" | head -2
wait
echo "--- VACUUM after it has ended"
psql -c "VACUUM (VERBOSE) holds_bloat" 2>&1 | grep -E "tuples:|removable cutoff" | head -2
