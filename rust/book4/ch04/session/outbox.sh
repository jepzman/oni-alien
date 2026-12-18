@ cargo build --quiet -p back-office -p pos-till --example outbox --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch04 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch04 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch04'
@ back-office migrate > /dev/null 2>&1; back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
till till.db sell 3
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 5
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_b4ch04 -Atc "SELECT till, invoice_no FROM till_sales ORDER BY invoice_no"
grep -c 'till-1-sale-1025' server.log
till till.db forget 1025
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
till till.db sell 2
till till.db tamper 1027
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_b4ch04 -Atc "SELECT count(*) FROM till_sales"
@ kill $(cat server.pid); sleep 1
