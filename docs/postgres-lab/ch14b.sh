pg_verifybackup /var/tmp/pglab/backup/base
psql -qc "CREATE EXTENSION IF NOT EXISTS amcheck"
TIMEFORMAT="pg_amcheck: %R s"
time pg_amcheck -d stagedoor --heapallindexed -j 4 && echo "pg_amcheck: no corruption found"
