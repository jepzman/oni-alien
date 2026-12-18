@ cargo build --quiet -p back-office -p pos-till --example outbox --example eis --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch08 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ printf '#!/bin/sh\nexec %s/debug/examples/eis "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/eis && chmod +x bin/eis
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch08 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch08'
@ back-office migrate > /dev/null 2>&1; back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
back-office einvoice-key einvoice.key > einvoice.pub; ls -l einvoice.key | cut -c1-10; wc -c < einvoice.pub
@ (EIS_FAIL_FIRST=1 eis $(cat einvoice.pub) 3100 > eis.log 2>&1 &); sleep 1
@ (BACK_OFFICE_EINVOICE_ENDPOINT=http://127.0.0.1:3100/einvoices BACK_OFFICE_EINVOICE_KEY=einvoice.key back-office > server.log 2>&1 & echo $! > server.pid); sleep 2
@ till till.db sell 2 > /dev/null
till till.db send http://127.0.0.1:3000 "$(cat till.token)" | grep Round
@ sleep 16
cat eis.log
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_b4ch08 -Atc "SELECT invoice_no, attempts, answer, delivered_at IS NOT NULL FROM einvoice_outbox ORDER BY invoice_no"
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_b4ch08 -Atc "SELECT body FROM einvoice_outbox WHERE invoice_no = 1024" | jq -c '{seller_tin, till, invoice, vatable_sales, vat, vat_exempt_sales, amount_due}'
@ kill $(cat server.pid); pkill -f 'examples/[e]is'; sleep 1
