@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && ln -s ${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}/debug/back-office bin/back-office
@ export PGPASSWORD=workshop; for d in $(psql -h 127.0.0.1 -U workshop -d postgres -Atc 'SELECT datname FROM pg_database WHERE datallowconn'); do psql -q -h 127.0.0.1 -U workshop -d $d -c 'DROP OWNED BY back_office_app, back_office_owner' > /dev/null 2>&1; done; psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch22 WITH (FORCE)' -c 'DROP DATABASE IF EXISTS back_office_ch21 WITH (FORCE)' -c 'DROP ROLE IF EXISTS back_office_app' -c 'DROP ROLE IF EXISTS back_office_owner' 2>/dev/null
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -v database=back_office_ch22 -v owner_password=owner-secret -v app_password=app-secret -f $WORKSHOP_RUST/crates/back-office/deploy/roles.sql
DATABASE_URL=postgres://back_office_owner:owner-secret@127.0.0.1/back_office_ch22 back-office config
printf 'addr = "0.0.0.0:3000"\npool_size = 8\nlog_format = "json"\n' > office.toml
BACK_OFFICE_CONFIG=office.toml BACK_OFFICE_POOL_SIZE=20 DATABASE_URL=postgres://back_office_owner:owner-secret@127.0.0.1/back_office_ch22 back-office config | cut -c1-80
! BACK_OFFICE_ADDR=localhost:three DATABASE_URL=postgres://x@127.0.0.1/x back-office config
! printf 'pool-size = 8\n' > typo.toml; BACK_OFFICE_CONFIG=typo.toml DATABASE_URL=postgres://x@127.0.0.1/x back-office config
! back-office config
printf 'postgres://back_office_owner:owner-secret@127.0.0.1/back_office_ch22' > owner_database_url
printf 'postgres://back_office_app:app-secret@127.0.0.1/back_office_ch22' > app_database_url
DATABASE_URL_FILE=owner_database_url back-office config | head -n 1 | cut -c1-80
@ DATABASE_URL_FILE=owner_database_url back-office migrate > /dev/null 2>&1
@ DATABASE_URL_FILE=owner_database_url BACK_OFFICE_PASSWORD='kape at dawn always' back-office add-staff olive owner > /dev/null 2>&1
@ DATABASE_URL_FILE=owner_database_url back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > old.token
@ DATABASE_URL_FILE=app_database_url BACK_OFFICE_MIGRATE=false LOG_FORMAT=json back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
head -n 1 server.log | jq -c '{message, config}'
@ DATABASE_URL_FILE=owner_database_url back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > new.token
for t in old new; do curl -s -o /dev/null -w "$t token: %{http_code}\n" -H "authorization: Bearer $(cat $t.token)" http://127.0.0.1:3000/v1/me; done
DATABASE_URL_FILE=owner_database_url back-office revoke-old-till-tokens "Counter 1" 2>/dev/null | tail -n 1
for t in old new; do curl -s -o /dev/null -w "$t token: %{http_code}\n" -H "authorization: Bearer $(cat $t.token)" http://127.0.0.1:3000/v1/me; done
PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c "ALTER ROLE back_office_app PASSWORD 'app-secret-2027'"
@ kill $(cat server.pid); sleep 1
DATABASE_URL_FILE=app_database_url BACK_OFFICE_MIGRATE=false back-office 2>&1 | grep -o 'password authentication failed for user "back_office_app"'
printf 'postgres://back_office_app:app-secret-2027@127.0.0.1/back_office_ch22' > app_database_url
@ DATABASE_URL_FILE=app_database_url BACK_OFFICE_MIGRATE=false back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
curl -s -w '%{http_code}\n' http://127.0.0.1:3000/health
@ kill $(cat server.pid); sleep 1
@ mkdir ctx && tar -C $WORKSHOP_RUST -chf - --exclude=./target --exclude='*/node_modules' --exclude='./book2/*/snapshot' --exclude='./book2/*/crates' --exclude='./book3/*/snapshot' --exclude='./book3/ch13/web/pkg' --exclude='./book3/ch21/edge/build' --exclude='./book3/ch21/edge/target' . | tar -C ctx -xf -
@ cp /root/.ccr/ca-bundle.crt $WORKSHOP_RUST/book3/ch20/session/agent-proxy.Dockerfile . && docker build -q --network host --build-arg HTTPS_PROXY=$HTTPS_PROXY -f agent-proxy.Dockerfile -t workshop/rust-builder:1.97 . > /dev/null
@ cd ctx
@ docker build --network host --build-arg BUILDER=workshop/rust-builder:1.97 -f crates/back-office/Dockerfile -t back-office:latest . > ../build.log 2>&1
@ cd crates/back-office/deploy
./make-secrets.sh && ls -ld secrets secrets/* | awk '{print $1, $NF}'
@ docker compose down -v > /dev/null 2>&1; true
@ docker compose up -d --quiet-pull > /dev/null 2>&1; for i in $(seq 60); do curl -sf -o /dev/null http://127.0.0.1:8080/health && break; sleep 1; done
curl -s -w ' %{http_code}\n' http://127.0.0.1:8080/health
docker inspect back-office-back-office-1 --format '{{range .Config.Env}}{{println .}}{{end}}' | grep -iE 'database|password'
docker exec back-office-back-office-1 /usr/local/bin/back-office config 2>/dev/null | head -n 1 | cut -c1-70
@ docker compose down -v > /dev/null 2>&1; rm -rf secrets
