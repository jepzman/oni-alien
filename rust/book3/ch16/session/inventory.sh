@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch16 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch16 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch16'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}'
@ printf '#!/bin/sh\njq -r '"'"'.memo, (.lines[] | "  \\(.account) \\(.name | .[0:28])  \\(.debit // "")  \\(.credit // "")")'"'"'\n' > bin/entry && chmod +x bin/entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock/receipts -H 'content-type: application/json' -d '{"date":"2026-12-01","supplier":"Benguet Growers","reference":"SI-1001","paid":"credit","lines":[{"barcode":"4801000000061","quantity":12,"cost":"3360.00","vat":"V"}]}' | entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock/receipts -H 'content-type: application/json' -d '{"date":"2026-12-01","supplier":"Marikina Market","reference":"OR-88","paid":"bank","lines":[{"barcode":"4802000000051","quantity":20,"cost":"1800.00","vat":"E"}]}' | entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock/receipts -H 'content-type: application/json' -d '{"date":"2026-12-08","supplier":"Benguet Growers","reference":"SI-1044","paid":"credit","lines":[{"barcode":"4801000000061","quantity":12,"cost":"3808.00","vat":"V"}]}' | entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock | jq -r '.[] | "\(.barcode)  \(.name)  \(.quantity) × \(.unit_cost) = \(.value)"'
curl -s http://127.0.0.1:3000/v1/sales -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d '{"invoice":2001,"at":"2026-12-09 10:15","paid_with":"cash","amount_due":"1060.00","lines":[{"barcode":"4801000000061","quantity":2,"unit_price":"395.00","vat":"V","discountable":false},{"barcode":"4801000000016","quantity":1,"unit_price":"150.00","vat":"V","discountable":true},{"barcode":"4802000000051","quantity":1,"unit_price":"120.00","vat":"E","discountable":true}]}' | jq -c
curl -s -b ana.cookies http://127.0.0.1:3000/v1/journal/5 | entry
curl -s http://127.0.0.1:3000/v1/refunds -H "authorization: Bearer $(cat till.token)" -H 'content-type: application/json' -d '{"memo":1,"invoice":2001,"at":"2026-12-09 14:00","paid_with":"cash","amount":"395.00","lines":[{"barcode":"4801000000061","quantity":1}]}' | jq -c
curl -s -b ana.cookies http://127.0.0.1:3000/v1/journal/7 | entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock/counts -H 'content-type: application/json' -d '{"date":"2026-12-09","barcode":"4802000000051","counted":18}' | entry
curl -s -b ana.cookies http://127.0.0.1:3000/v1/stock | jq -r '.[] | "\(.barcode)  \(.name)  \(.quantity) × \(.unit_cost) = \(.value)"'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/balances | jq -r '.[] | select(.code | test("^(1200|1300|2010|1020|5010|5020)$")) | "\(.code)  \(.name)  \(.balance)"'
@ kill $(cat server.pid); sleep 1
