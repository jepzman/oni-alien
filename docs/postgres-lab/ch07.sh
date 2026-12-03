psql -qc "CREATE EXTENSION IF NOT EXISTS pg_stat_statements"
psql -qc "SELECT pg_stat_statements_reset()" >/dev/null
for f in nplus1 joined; do
  echo "== $f"
  pgbench -n -c 1 -T 5 -f lab/$f.sql | grep -E "tps|latency average"
done
psql -c "SELECT calls, round(mean_exec_time::numeric, 3) AS mean_ms, round(total_exec_time::numeric) AS total_ms,
                left(regexp_replace(query, '\s+', ' ', 'g'), 58) AS query
         FROM pg_stat_statements
         WHERE query ILIKE '%tickets%'
         ORDER BY total_exec_time DESC LIMIT 3"
