@ cd $WORKSHOP_RUST/crates/back-office
@ cargo leptos build --release > $WORKSHOP_RUST/leptos-build.log 2>&1
@ mkdir -p ../../bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch11 BACK_OFFICE_SITE=%s/target/site NO_COLOR=1 exec %s/release/back-office "$@"\n' "$WORKSHOP_RUST" "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > $WORKSHOP_RUST/back-office && chmod +x $WORKSHOP_RUST/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch11 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch11'
@ BACK_OFFICE_PASSWORD='ensaymada at seven' $WORKSHOP_RUST/back-office add-staff ana manager > /dev/null 2>&1
for f in back-office.css back-office.js back-office.wasm; do printf '%-18s %8s bytes\n' $f $(stat -c %s ../../target/site/pkg/$f); done
gzip -9 -c ../../target/site/pkg/back-office.wasm | wc -c
@ $WORKSHOP_RUST/back-office > $WORKSHOP_RUST/server.log 2>&1 & echo $! > $WORKSHOP_RUST/server.pid; sleep 2
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/api/products -d search=coffee
curl -s -w ' %{http_code}\n' http://127.0.0.1:3000/api/sign-in -d username=ana -d password=guess
curl -s -w ' %{http_code}\n' -c ana.cookies http://127.0.0.1:3000/api/sign-in -d username=ana -d 'password=ensaymada at seven'
curl -s -w ' %{http_code}\n' -b ana.cookies http://127.0.0.1:3000/api/products -d search=coffee
curl -s -b ana.cookies http://127.0.0.1:3000/ | grep -o '<td>[A-Z][a-z][^<]*</td>'
node $WORKSHOP_RUST/book3/ch11/drive.cjs http://127.0.0.1:3000/
@ kill $(cat $WORKSHOP_RUST/server.pid); sleep 1
