@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch07 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch07' -c 'CREATE DATABASE back_office_ch07'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ RUST_LOG=info back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}'
curl -s -b ana.cookies -H 'x-request-id: till-1-sale-1025' -X PUT http://127.0.0.1:3000/v1/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"155"}'
curl -s -o /dev/null -b ana.cookies http://127.0.0.1:3000/v1/products/4801000000030
curl -s -o /dev/null -b ana.cookies http://127.0.0.1:3000/v1/products/4801000000047
curl -s -o /dev/null -b ana.cookies http://127.0.0.1:3000/v1/products/4809999999999
curl -s -o /dev/null http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"guess"}'
curl -s -w '%{http_code}\n' http://127.0.0.1:3000/health
curl -s http://127.0.0.1:3000/metrics | grep '^http_requests_total' | sort
@ kill $(cat server.pid); sleep 1
sed -E 's/^[0-9T:.-]+Z +//; s/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/<uuid>/g; s/latency=[0-9.]+ [a-zµ]+/latency=…/' server.log
