@ cd $WORKSHOP_RUST
@ cargo build --quiet -p back-office
@ T=${CARGO_TARGET_DIR:-target}; $T/debug/back-office > /dev/null 2>&1 & echo $! > $T/back-office.pid; sleep 1
curl -s 'http://127.0.0.1:3000/products?q=coffee' | jq -c '.[]'
curl -s http://127.0.0.1:3000/products/4801000000030
curl -si -X POST http://127.0.0.1:3000/products -H 'content-type: application/json' -d '{"barcode":"4801000000078","name":"Sagada beans 1 kg","price":"1150","vat":"V"}'
curl -si -X PUT http://127.0.0.1:3000/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"155"}'
@ kill $(cat ${CARGO_TARGET_DIR:-target}/back-office.pid)
