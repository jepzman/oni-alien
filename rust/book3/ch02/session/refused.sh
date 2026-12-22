@ cd $WORKSHOP_RUST
@ cargo build --quiet -p back-office
@ T=${CARGO_TARGET_DIR:-target}; $T/debug/back-office > /dev/null 2>&1 & echo $! > $T/back-office.pid; sleep 1
curl -si http://127.0.0.1:3000/products/4809999999999
curl -s -w '\n%{http_code}\n' -X POST http://127.0.0.1:3000/products -H 'content-type: application/json' -d '{"barcode":"4802000000051","name":"Saba","price":"80","vat":"E"}'
curl -s -w '\n%{http_code}\n' -X POST http://127.0.0.1:3000/products -H 'content-type: application/json' -d '{"barcode":"4801000000085","name":"Polvoron","price":"12.345","vat":"V"}'
curl -s -w '\n%{http_code}\n' -X POST http://127.0.0.1:3000/products -H 'content-type: application/json' -d '{"barcode":"4801000000085","name":"Polvoron"}'
curl -s -w '\n%{http_code}\n' -X POST http://127.0.0.1:3000/products -d 'barcode=4801000000085'
@ kill $(cat ${CARGO_TARGET_DIR:-target}/back-office.pid)
