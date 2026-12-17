@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch15 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch15 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch15'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}'
@ printf '%s' '{"invoice":1025,"at":"2026-12-15 09:42","paid_with":"cash","amount_due":"505.00","lines":[{"barcode":"4801000000016","quantity":2,"unit_price":"150.00","vat":"V","discountable":true},{"barcode":"4801000000030","quantity":1,"unit_price":"85.00","vat":"V","discountable":true},{"barcode":"4802000000051","quantity":1,"unit_price":"120.00","vat":"E","discountable":true}]}' > sale-1025.json
cat sale-1025.json | jq -c '{invoice, paid_with, amount_due, lines: [.lines[] | "\(.quantity) × \(.barcode) @ \(.unit_price) \(.vat)"]}'
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d @sale-1025.json
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d @sale-1025.json
jq -c '.invoice = 1026 | .amount_due = "500.00"' sale-1025.json | curl -s http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d @- | jq -c '{status, errors: [.errors[].message]}'
jq -c '.invoice = 1026 | .at = "2026-12-15 11:20" | .amount_due = "371.00" | .discount = {kind: "senior", holder_name: "Remedios Cruz", id_no: "OSCA-MKN-0001"}' sale-1025.json | curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d @-
curl -s -b ana.cookies http://127.0.0.1:3000/v1/journal/2 | jq -r '.memo, (.lines[] | "  \(.account) \(.name | .[0:28])  \(.debit // "")  \(.credit // "")")'
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d '{"invoice":1027,"at":"2026-12-15 15:05","paid_with":"card","amount_due":"545.00","lines":[{"barcode":"4801000000061","quantity":1,"unit_price":"395.00","vat":"V","discountable":false},{"barcode":"4801000000016","quantity":1,"unit_price":"150.00","vat":"V","discountable":true}]}'
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/v1/refunds -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d '{"memo":1,"invoice":1025,"at":"2026-12-15 16:30","paid_with":"cash","amount":"150.00","lines":[{"barcode":"4801000000016","quantity":1}]}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/journal/4 | jq -r '.memo, (.lines[] | "  \(.account) \(.name | .[0:28])  \(.debit // "")  \(.credit // "")")'
curl -s http://127.0.0.1:3000/v1/refunds -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d '{"memo":2,"invoice":1025,"at":"2026-12-15 16:40","paid_with":"cash","amount":"300.00","lines":[{"barcode":"4801000000016","quantity":2}]}' | jq -c '{status, errors: [.errors[].message]}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/sales -H 'content-type: application/json' -d @sale-1025.json | jq -c '{status, detail}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/cash-counts -H 'content-type: application/json' -d '{"till":"Counter 1","date":"2026-12-15","float":"2000","counted":"2721"}' | jq -c
curl -s -b ana.cookies http://127.0.0.1:3000/v1/card-settlements -H 'content-type: application/json' -d '{"reference":"ACQ-20261216-0001","date":"2026-12-16","gross":"545","fees":"13.08"}' | jq -r '.memo, (.lines[] | "  \(.account) \(.name | .[0:28])  \(.debit // "")  \(.credit // "")")'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/balances | jq -r '.[] | "\(.code)  \(.name)  \(.balance)"'
@ kill $(cat server.pid); sleep 1
