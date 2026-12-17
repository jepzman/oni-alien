@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir ctx && tar -C $WORKSHOP_RUST -chf - --exclude=./target --exclude='*/node_modules' --exclude='./book2/*/snapshot' --exclude='./book2/*/crates' --exclude='./book3/*/snapshot' --exclude='./book3/ch13/web/pkg' --exclude='./book3/ch21/edge/build' . | tar -C ctx -xf -
@ cp /root/.ccr/ca-bundle.crt $WORKSHOP_RUST/book3/ch20/session/agent-proxy.Dockerfile . && docker build -q --network host --build-arg HTTPS_PROXY=$HTTPS_PROXY -f agent-proxy.Dockerfile -t workshop/rust-builder:1.97 . > /dev/null
@ cd ctx
@ docker build --network host --build-arg BUILDER=workshop/rust-builder:1.97 -f crates/back-office/Dockerfile -t back-office:ch21 . > ../build.log 2>&1
@ export PGPASSWORD=workshop; for d in $(psql -h 127.0.0.1 -U workshop -d postgres -Atc 'SELECT datname FROM pg_database WHERE datallowconn'); do psql -q -h 127.0.0.1 -U workshop -d $d -c 'DROP OWNED BY back_office_app, back_office_owner' > /dev/null 2>&1; done; psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch21 WITH (FORCE)' -c 'DROP DATABASE IF EXISTS back_office_ch22 WITH (FORCE)' -c 'DROP DATABASE IF EXISTS back_office_try21 WITH (FORCE)' -c 'DROP ROLE IF EXISTS back_office_app' -c 'DROP ROLE IF EXISTS back_office_owner' 2>/dev/null
@ cd $WORKSHOP_RUST/crates/back-office
PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -v database=back_office_ch21 -v owner_password=owner-secret -v app_password=app-secret -f deploy/roles.sql
DATABASE_URL=postgres://back_office_owner:owner-secret@127.0.0.1/back_office_ch21 ${CARGO_TARGET_DIR:-target}/debug/back-office migrate 2>/dev/null
DATABASE_URL=postgres://back_office_app:app-secret@127.0.0.1/back_office_ch21 BACK_OFFICE_MIGRATE=true ${CARGO_TARGET_DIR:-target}/debug/back-office migrate 2>&1 | grep -o 'permission denied for schema public'
PGPASSWORD=app-secret psql -h 127.0.0.1 -U back_office_app -d back_office_ch21 -c "ALTER TABLE audit_log DISABLE TRIGGER audit_log_append_only" -c "DELETE FROM journal_entries" -c "UPDATE products SET price_centavos = 15500 WHERE barcode = '4801000000016'" 2>&1
systemd-analyze security --offline=true deploy/back-office.service 2>&1 | tail -n 1
@ cd deploy
@ printf 'POSTGRES_PASSWORD=postgres-secret\nOWNER_PASSWORD=owner-secret\nAPP_PASSWORD=app-secret\nIMAGE=back-office:ch21\n' > .env
@ docker compose down -v > /dev/null 2>&1; true
docker compose up -d --quiet-pull 2>&1 | grep -c Started
@ for i in $(seq 60); do curl -sf -o /dev/null http://127.0.0.1:8080/health && break; sleep 1; done
docker compose ps -a --format '{{.Service}}: {{.State}}' | sort
curl -s -w ' %{http_code}\n' http://127.0.0.1:8080/health
curl -s -o /dev/null -w '/metrics from outside: %{http_code}\n' http://127.0.0.1:8080/metrics
curl -s -D - -o /dev/null -H 'accept-encoding: gzip' http://127.0.0.1:8080/ | grep -iE '^(HTTP|content-encoding|x-content-type|referrer)' | tr -d '\r'
docker compose logs migrate --no-log-prefix 2>&1 | tail -n 1
@ docker compose down -v > /dev/null 2>&1; rm .env
@ cd $WORKSHOP_RUST/book3/ch21/edge
@ npm ci --silent --no-audit --no-fund && worker-build --release > /dev/null 2>&1
ls -l build/index_bg.wasm | awk '{print $5, $9}'
@ (WRANGLER_SEND_METRICS=false npx wrangler dev --port 8787 --ip 127.0.0.1 > wrangler.log 2>&1 &); for i in $(seq 60); do curl -sf -o /dev/null 'http://127.0.0.1:8787/vat?price=1' && break; sleep 2; done
curl -s -D - 'http://127.0.0.1:8787/vat?price=395&vat=V' | grep -iE '^(HTTP|cache-control)|gross' | tr -d '\r'
curl -s 'http://127.0.0.1:8787/vat?price=120&vat=E'; echo
curl -s -w ' %{http_code}\n' 'http://127.0.0.1:8787/vat?price=abc'
@ pkill -f '[w]rangler dev'; pkill -f '[w]orkerd'; rm -f wrangler.log; true
