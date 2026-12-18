@ cargo build --quiet -p back-office -p pos-till --example outbox --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch05 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch05 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch05'
@ back-office migrate > /dev/null 2>&1; BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}' > /dev/null
till till.db pull http://127.0.0.1:3000 "$(cat till.token)" now
curl -s -b ana.cookies -X PUT http://127.0.0.1:3000/v1/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"160"}'; echo
curl -s -b ana.cookies http://127.0.0.1:3000/v1/products/4801000000030/scheduled-prices -H 'content-type: application/json' -d '{"price":"90","from":"2030-01-01 06:00"}' | jq -c '{seq, name, price, from}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/products -H 'content-type: application/json' -d '{"barcode":"4801000000078","name":"Calamansi juice","price":"95","vat":"V"}'; echo
curl -s http://127.0.0.1:3000/v1/catalogue/changes?after=6 -H "authorization: Bearer $(cat till.token)" | jq -c '.changes[] | [.seq, .name, .price]'
till till.db pull http://127.0.0.1:3000 "$(cat till.token)" now
@ kill $(cat server.pid); sleep 1
till till.db apply "2030-01-01 05:59"
till till.db apply "2030-01-01 06:00"
