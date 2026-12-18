@ cargo build --quiet -p back-office -p pos-till --example outbox --manifest-path $WORKSHOP_RUST/Cargo.toml
@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_b4ch06 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ printf '#!/bin/sh\nexec %s/debug/examples/outbox "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/till && chmod +x bin/till
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_b4ch06 WITH (FORCE)' -c 'CREATE DATABASE back_office_b4ch06'
@ back-office migrate > /dev/null 2>&1; BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office new-till-token "Counter 1" 2>/dev/null | tail -n 1 > till.token
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}' > /dev/null
@ till till.db sell 2 > /dev/null
cp till.db yesterday.db
till till.db sell 1
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
cp yesterday.db till.db
till till.db sell 1 "2026-12-15 11:05"
till till.db sell 1 "2031-01-01 09:00"
@ till till.db sell 1 > /dev/null; till till.db tamper 1028 > /dev/null; till till.db sell 1 > /dev/null
till till.db send http://127.0.0.1:3000 "$(cat till.token)"
@ sleep 1
curl -s -b ana.cookies http://127.0.0.1:3000/v1/review | jq '.[] | {till, gaps, ahead, refused: [.refused[] | "\(.number) \(.status): \(.problem)"]}'
@ curl -s -b ana.cookies http://127.0.0.1:3000/v1/review | jq '.[0].refused[] | select(.number == 1026) | .id' > refusal.id
curl -s -b ana.cookies http://127.0.0.1:3000/v1/review/$(cat refusal.id)/resolve -H 'content-type: application/json' -d '{"note":"till restored from a backup; second 1026 posted by hand and reported to the accountant"}' -w '%{http_code}\n'
till till.db resolve 1026 "same number issued twice after a restore; see the back office's review"
curl -s -b ana.cookies http://127.0.0.1:3000/v1/review | jq -c '.[] | {gaps, refused: [.refused[].number]}'
@ kill $(cat server.pid); sleep 1
