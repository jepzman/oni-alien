@ cd $WORKSHOP_RUST
@ cargo build --quiet -p back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch03' -c 'CREATE DATABASE back_office_ch03'
@ T=${CARGO_TARGET_DIR:-target}; DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch03 $T/debug/back-office > /dev/null 2>&1 & echo $! > $T/back-office.pid; sleep 2
curl -s 'http://127.0.0.1:3000/products?q=coffee' | jq -c '.[]'
curl -s -X PUT http://127.0.0.1:3000/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"155"}'
curl -s -X PUT http://127.0.0.1:3000/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"160"}'
curl -s -w '\n%{http_code}\n' -X PUT http://127.0.0.1:3000/products/4801000000016/price -H 'content-type: application/json' -d '{"price":"-5"}'
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_ch03 -c 'SELECT barcode, old_centavos, new_centavos FROM price_changes ORDER BY id'
PGPASSWORD=workshop psql -h 127.0.0.1 -U workshop -d back_office_ch03 -c 'SELECT version, description, success FROM _sqlx_migrations'
@ kill $(cat ${CARGO_TARGET_DIR:-target}/back-office.pid)
