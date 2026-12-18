# For each DDL: start it in the background, then time an INSERT that starts 0.3 s later.
psql -qc "DROP INDEX IF EXISTS scans_ticket_idx; ALTER TABLE scans DROP CONSTRAINT IF EXISTS gate_nonempty" 2>/dev/null
probe() {   # $1 = label, $2 = DDL
  echo "== $1"
  ( s=$(date +%s%N); psql -qc "$2" ; e=$(date +%s%N); echo "   DDL took $(( (e-s)/1000000 )) ms" ) &
  sleep 0.3
  s=$(date +%s%N); psql -qc "INSERT INTO scans(ticket_id, scanned_at, gate) VALUES (1, now(), 'gate-1')"; e=$(date +%s%N)
  echo "   INSERT that started 0.3 s later took $(( (e-s)/1000000 )) ms"
  wait
}
probe "CREATE INDEX" "CREATE INDEX scans_ticket_idx ON scans(ticket_id)"
psql -qc "DROP INDEX scans_ticket_idx"
probe "CREATE INDEX CONCURRENTLY" "CREATE INDEX CONCURRENTLY scans_ticket_idx ON scans(ticket_id)"
probe "ADD CONSTRAINT ... CHECK (validates while blocking)" "ALTER TABLE scans ADD CONSTRAINT gate_nonempty CHECK (md5(gate || ticket_id::text) <> '')"
psql -qc "ALTER TABLE scans DROP CONSTRAINT gate_nonempty"
probe "ADD CONSTRAINT ... CHECK NOT VALID" "ALTER TABLE scans ADD CONSTRAINT gate_nonempty CHECK (md5(gate || ticket_id::text) <> '') NOT VALID"
probe "VALIDATE CONSTRAINT" "ALTER TABLE scans VALIDATE CONSTRAINT gate_nonempty"
psql -Atc "select 'constraint validated: '||convalidated from pg_constraint where conname='gate_nonempty'"
