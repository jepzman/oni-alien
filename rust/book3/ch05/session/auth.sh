@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch05 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch05' -c 'CREATE DATABASE back_office_ch05'
BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager
BACK_OFFICE_PASSWORD='pandesal at six' back-office add-staff ben cashier
! BACK_OFFICE_PASSWORD='short' back-office add-staff cy cashier
@ back-office new-till-token "Counter 1" > till.token
@ back-office > /dev/null 2>&1 & echo $! > server.pid; sleep 2
curl -s http://127.0.0.1:3000/v1/products/4801000000016 | jq -c .
curl -si -c ben.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ben","password":"pandesal at six"}' | grep -i -E '^HTTP|^set-cookie' | sed -E 's/bo_session=[0-9a-f]{64}/bo_session=<64 hex digits>/'
curl -s -b ben.cookies http://127.0.0.1:3000/v1/me
curl -s -b ben.cookies -X PUT http://127.0.0.1:3000/v1/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"155"}' | jq -c .
curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}'
curl -s -b ana.cookies -X PUT http://127.0.0.1:3000/v1/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"155"}'
curl -s -H "Authorization: Bearer $(cat till.token)" http://127.0.0.1:3000/v1/me
curl -s -H "Authorization: Bearer $(cat till.token)" -X PUT http://127.0.0.1:3000/v1/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"1"}' | jq -c .
curl -s http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"guess"}' | jq -c .
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_ch05 -c 'SELECT username, role, left(password_hash, 31) AS password_hash FROM staff'
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_ch05 -c 'SELECT count(*) AS sessions, min(length(token_hash)) AS hash_length FROM sessions'
@ kill $(cat server.pid)
