@ cargo build --quiet -p back-office -p pos-till --example outbox --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4appc NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4appc WITH (FORCE)' -c 'CREATE DATABASE back_office_b4appc'
back-office migrate 2>/dev/null | grep -v INFO
BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager 2>/dev/null | grep -v INFO
back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > counter-1.token
back-office new-till-token "Counter 2" 2>/dev/null | tail -n 1 > counter-2.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}' > /dev/null
till counter-1.db pull http://127.0.0.1:3000 "$(cat counter-1.token)" now | grep -E '^(pulled|applied)'
till counter-2.db pull http://127.0.0.1:3000 "$(cat counter-2.token)" now | grep -E '^(pulled|applied)'
till counter-1.db sell 2 | grep '^sold'
till counter-2.db sell 1 | grep '^sold'
till counter-1.db send http://127.0.0.1:3000 "$(cat counter-1.token)" | grep "^Round"
till counter-2.db send http://127.0.0.1:3000 "$(cat counter-2.token)" | grep "^Round"
till counter-1.db heartbeat http://127.0.0.1:3000 "$(cat counter-1.token)"
till counter-2.db heartbeat http://127.0.0.1:3000 "$(cat counter-2.token)"
curl -s -b ana.cookies http://127.0.0.1:3000/v1/tills | jq -c '.[] | {till, version, level, reasons}'
@ kill $(cat server.pid); sleep 1
