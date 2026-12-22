@ cargo build --quiet -p back-office --manifest-path $WORKSHOP_RUST/Cargo.toml
@ mkdir -p bin && printf '#!/bin/sh\nDATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch14 NO_COLOR=1 exec %s/debug/back-office "$@"\n' "${CARGO_TARGET_DIR:-$WORKSHOP_RUST/target}" > bin/back-office && chmod +x bin/back-office
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch14 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch14'
@ BACK_OFFICE_PASSWORD='kape at dawn always' back-office add-staff olive owner > /dev/null 2>&1
@ BACK_OFFICE_PASSWORD='ensaymada at seven' back-office add-staff ana manager > /dev/null 2>&1
@ back-office > server.log 2>&1 & echo $! > server.pid; sleep 2
@ curl -s -c olive.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"olive","password":"kape at dawn always"}'
@ curl -s -c ana.cookies http://127.0.0.1:3000/v1/sign-in -H 'content-type: application/json' -d '{"username":"ana","password":"ensaymada at seven"}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/accounts | jq -r '.[] | "\(.code)  \(.name)  (\(.kind)\(if .contra then ", contra" else "" end))"'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-01","memo":"Opening: owner'"'"'s capital paid into the bank","lines":[{"account":"1020","debit":"500,000"},{"account":"3010","credit":"500,000"}]}' | jq -c
curl -s -b ana.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-01","memo":"Try","lines":[{"account":"1010","debit":"1"},{"account":"3010","credit":"1"}]}' | jq -c '{status, detail}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-32","memo":"Float","lines":[{"account":"1010","debit":"5000"},{"account":"1020","credit":"500"}]}' | jq -c '{status, errors: [.errors[].message]}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-01","memo":"Float","lines":[{"account":"1010","debit":"5000"},{"account":"1090","credit":"5000"}]}' | jq -c '{status, errors: [.errors[].message]}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-01","memo":"Change float for the till","lines":[{"account":"1010","debit":"50000"},{"account":"1020","credit":"50000"}]}' | jq -c '{id, lines}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal/2/reverse -H 'content-type: application/json' -d '{"date":"2026-12-01"}' | jq -c '{id, memo, reverses, lines}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal -H 'content-type: application/json' -d '{"date":"2026-12-01","memo":"Change float for the till","lines":[{"account":"1010","debit":"5000"},{"account":"1020","credit":"5000"}]}' | jq -c '{id, lines}'
curl -s -b olive.cookies http://127.0.0.1:3000/v1/journal/2/reverse -H 'content-type: application/json' -d '{"date":"2026-12-02"}' | jq -c '{status, detail}'
curl -s -b ana.cookies http://127.0.0.1:3000/v1/balances | jq -r '.[] | "\(.code)  \(.name)  \(.balance)"'
! PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d back_office_ch14 -c "UPDATE journal_lines SET debit_centavos = 500000 WHERE entry_id = 4 AND line_no = 1"
@ kill $(cat server.pid); sleep 1
