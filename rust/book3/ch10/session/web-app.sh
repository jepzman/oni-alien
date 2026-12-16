@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch10 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch10 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch10'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office > server.log 2>&1 & echo $! > $WORKSHOP_RUST/server.pid
@ cd $WORKSHOP_RUST/crates/back-office
trunk build --release 2>&1 | grep -o 'INFO success'
for f in index.html back-office.css back-office.js back-office_bg.wasm; do printf '%-20s %8s bytes\n' $f $(stat -c %s ../../target/back-office-dist/$f); done
gzip -9 -c ../../target/back-office-dist/back-office_bg.wasm | wc -c
@ trunk serve --release --no-autoreload > ../../target/trunk-serve.log 2>&1 & echo $! > $WORKSHOP_RUST/trunk.pid; for i in $(seq 180); do curl -sf -o /dev/null http://127.0.0.1:8080/ && break; sleep 1; done
node $WORKSHOP_RUST/book3/ch10/drive.cjs http://127.0.0.1:8080/
@ kill $(cat $WORKSHOP_RUST/server.pid $WORKSHOP_RUST/trunk.pid); sleep 1
