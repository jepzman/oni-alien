@ cd $WORKSHOP_RUST
SQLX_OFFLINE=true cargo test -q -p system-tests --test agreement 2>&1 | grep 'test result'
sed -i 's/TaxTreatment::ZeroRated => "Z",/TaxTreatment::ZeroRated => "E",/' crates/pos-protocol/src/lib.rs
SQLX_OFFLINE=true cargo test -q -p system-tests --test agreement 2>&1 | grep 'test result'
@ sed -i 's/TaxTreatment::ZeroRated => "E",/TaxTreatment::ZeroRated => "Z",/' crates/pos-protocol/src/lib.rs
DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office SQLX_OFFLINE=true cargo test -q -p system-tests --test a_day -- --include-ignored 2>&1 | grep 'test result'
@ cd crates/back-office
@ SQLX_OFFLINE=true cargo leptos build --release > $WORKSHOP_RUST/leptos-build.log 2>&1
@ cd $WORKSHOP_RUST
@ cargo build --quiet -p pos-till --example outbox
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch09 BACK_OFFICE_SITE=%s/target/site NO_COLOR=1 exec %s/release/back-office "$@"\n' "$WORKSHOP_RUST" "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch09 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch09'
@ bin/back-office migrate > /dev/null 2>&1; BACK_OFFICE_PASSWORD='ensaymada at seven' bin/back-office add-staff ana manager > /dev/null 2>&1
@ bin/back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ bin/back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ bin/till till.db pull http://127.0.0.1:3000 "$(cat till.token)" now > /dev/null
node book4/ch09/drive.cjs http://127.0.0.1:3000/ 165
bin/till till.db pull http://127.0.0.1:3000 "$(cat till.token)" now | grep -E "^(pulled|applied)|Cappuccino"
@ kill $(cat server.pid); sleep 1
