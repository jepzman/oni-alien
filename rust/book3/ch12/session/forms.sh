@ cd $WORKSHOP_RUST/crates/back-office
@ cargo leptos build --release > $WORKSHOP_RUST/leptos-build.log 2>&1
@ mkdir -p ../../bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch12 BACK_OFFICE_SITE=%s/target/site NO_COLOR=1 exec %s/release/back-office "$@"\n' "$WORKSHOP_RUST" "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > $WORKSHOP_RUST/back-office && chmod +x $WORKSHOP_RUST/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch12 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch12'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' $WORKSHOP_RUST/back-office add-staff ana manager > /dev/null 2>&1
@ BACK_OFFICE_PASSWORD='pandesal at six' $WORKSHOP_RUST/back-office add-staff ben cashier > /dev/null 2>&1
@ $WORKSHOP_RUST/back-office > $WORKSHOP_RUST/server.log 2>&1 & echo $! > $WORKSHOP_RUST/server.pid; sleep 2
node $WORKSHOP_RUST/book3/ch12/drive.cjs http://127.0.0.1:3000/
@ kill $(cat $WORKSHOP_RUST/server.pid); sleep 1
