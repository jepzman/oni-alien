@ cd $WORKSHOP_RUST
@ cargo build --quiet -p back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch04' -c 'CREATE DATABASE back_office_ch04'
@ T=${CARGO_TARGET_DIR:-target}; DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch04 $T/debug/back-office > /dev/null 2>&1 & echo $! > $T/back-office.pid; sleep 2
curl -si -X POST http://127.0.0.1:3000/v1/products -H 'content-type: application/json' -d '{"barcode":"48010","name":" ","price":"12.345","vat":"X"}'
curl -s -X POST http://127.0.0.1:3000/v1/products -H 'content-type: application/json' -d '{"barcode":"4801000000085","name":"Polvoron"}' | jq -c .
curl -s -X POST http://127.0.0.1:3000/v1/products -H 'content-type: application/json' -d '{"barcode" "4801000000085"}' | jq -c .
curl -s -X POST http://127.0.0.1:3000/v1/products -d 'barcode=4801000000085' | jq -c .
curl -s -X POST http://127.0.0.1:3000/v1/products -H 'content-type: application/json' -d '{"barcode":"4802000000051","name":"Saba","price":"80","vat":"E"}' | jq -c .
curl -s http://127.0.0.1:3000/v1/products/4809999999999 | jq -c .
curl -s http://127.0.0.1:3000/products | jq -c .
curl -s http://127.0.0.1:3000/v1/products/4801000000016 | jq -c .
@ kill $(cat ${CARGO_TARGET_DIR:-target}/back-office.pid)
