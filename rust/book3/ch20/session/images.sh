@ mkdir ctx && tar -C $WORKSHOP_RUST -chf - --exclude=./target --exclude='*/node_modules' --exclude='./book2/*/snapshot' --exclude='./book2/*/crates' --exclude='./book3/*/snapshot' --exclude='./book3/ch13/web/pkg' . | tar -C ctx -xf -
@ cp /root/.ccr/ca-bundle.crt $WORKSHOP_RUST/book3/ch20/session/agent-proxy.Dockerfile . && docker build -q --network host --build-arg HTTPS_PROXY=$HTTPS_PROXY -f agent-proxy.Dockerfile -t workshop/rust-builder:1.97 . > /dev/null
@ cd ctx
@ docker build --network host --build-arg BUILDER=workshop/rust-builder:1.97 -f crates/back-office/Dockerfile -t back-office:ch20 . > ../build.log 2>&1
docker image ls --format '{{.Repository}}:{{.Tag}}  {{.Size}}' back-office:ch20
docker image ls --format '{{.Repository}}:{{.Tag}}  {{.Size}}' rust:1.97-slim-trixie
docker history back-office:ch20 --format '{{.Size}}\t{{.CreatedBy}}' | grep -v '^0B' | cut -c1-110
@ PGPASSWORD=workshop psql -q -h 127.0.0.1 -U workshop -d postgres -c 'DROP DATABASE IF EXISTS back_office_ch20 WITH (FORCE)' -c 'CREATE DATABASE back_office_ch20'
@ docker rm -f back-office > /dev/null 2>&1; true
docker run -d --name back-office --network host -e DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch20 back-office:ch20 > /dev/null
@ sleep 3
curl -s -w '%{http_code}\n' http://127.0.0.1:3000/health
curl -s -w ' %{http_code}\n' -o /dev/null http://127.0.0.1:3000/
curl -s -o /dev/null -w '%{http_code} %{content_type}\n' http://127.0.0.1:3000/pkg/back-office.wasm
docker inspect -f 'user {{.Config.User}}, entrypoint {{.Config.Entrypoint}}' back-office:ch20
! docker exec back-office sh -c 'cat /etc/passwd'
docker stop back-office
docker logs back-office 2>&1 | jq -c '{level, message}'
@ docker rm back-office > /dev/null
@ cd $WORKSHOP_RUST
@ cargo build --quiet --release -p back-office --target x86_64-unknown-linux-musl 2>/dev/null
file ${CARGO_TARGET_DIR:-target}/x86_64-unknown-linux-musl/release/back-office | cut -d, -f2,4
@ mkdir -p static-image && cp ${CARGO_TARGET_DIR:-target}/x86_64-unknown-linux-musl/release/back-office static-image/ && docker create --name site-from back-office:ch20 > /dev/null && docker cp -q site-from:/srv/back-office/site static-image/site && docker rm site-from > /dev/null
@ docker build -q -f crates/back-office/Dockerfile.static -t back-office:static static-image > /dev/null
docker image ls --format '{{.Repository}}:{{.Tag}}  {{.Size}}' back-office:static
docker run -d --name back-office-static --network host -e DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office_ch20 back-office:static > /dev/null
@ sleep 2
curl -s -w '%{http_code}\n' http://127.0.0.1:3000/health
@ docker rm -f back-office-static > /dev/null
