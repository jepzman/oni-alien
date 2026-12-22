@ cargo build --quiet -p back-office -p pos-till --example outbox --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch07 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch07 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch07'
@ back-office migrate > /dev/null 2>&1; BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}' > /dev/null
@ till till.db sell 2 > /dev/null
till till.db z "2026-12-15 21:00"
till till.db heartbeat http://127.0.0.1:3000 "$(cat till.token)"
curl -s -b ana.cookies http://127.0.0.1:3000/v1/tills | jq -c '.[] | {till, version, level, reasons}'
till till.db rewrite-journal 1 "270.00" "170.00"
till till.db verify
till till.db heartbeat http://127.0.0.1:3000 "$(cat till.token)"
curl -s -b ana.cookies http://127.0.0.1:3000/v1/tills | jq -c '.[] | {level, reasons}'
till till.db crash logs
till till.db send-crashes logs http://127.0.0.1:3000 "$(cat till.token)" no
till till.db send-crashes logs http://127.0.0.1:3000 "$(cat till.token)" yes
ls logs
@ kill $(cat server.pid); sleep 1
