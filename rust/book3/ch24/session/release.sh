@ mkdir ctx && tar -C $WORKSHOP_RUST -chf - --exclude=./target --exclude='*/node_modules' --exclude='./book2/*/snapshot' --exclude='./book2/*/crates' --exclude='./book3/*/snapshot' --exclude='./book3/ch13/web/pkg' --exclude='./book3/ch21/edge/build' . | tar -C ctx -xf -
@ cp /root/.ccr/ca-bundle.crt $WORKSHOP_RUST/book3/ch20/session/agent-proxy.Dockerfile . && docker build -q --network host --build-arg HTTPS_PROXY=$HTTPS_PROXY -f agent-proxy.Dockerfile -t workshop/rust-builder:1.97 . > /dev/null
@ cd ctx
@ docker build --network host --build-arg BUILDER=workshop/rust-builder:1.97 --build-arg BACK_OFFICE_COMMIT=2222222 -f crates/back-office/Dockerfile -t back-office:2222222 . > ../build.log 2>&1
@ rm crates/back-office/migrations/0010_search_index.sql
@ docker build --network host --build-arg BUILDER=workshop/rust-builder:1.97 --build-arg BACK_OFFICE_COMMIT=1111111 -f crates/back-office/Dockerfile -t back-office:1111111 . >> ../build.log 2>&1
@ printf 'FROM back-office:2222222\nENV BACK_OFFICE_ADDR=0.0.0.0:3001\nLABEL org.opencontainers.image.revision=3333333\n' | docker build -q -t back-office:3333333 - > /dev/null
@ cd ..
@ cp -r $WORKSHOP_RUST/crates/back-office/deploy server
@ cd server
@ docker compose -p back-office down -v > /dev/null 2>&1; ./make-secrets.sh
docker image inspect -f '{{index .Config.Labels "org.opencontainers.image.revision"}}' back-office:1111111 back-office:2222222 back-office:3333333
./deploy.sh back-office:1111111
docker compose exec db psql -U postgres -d back_office -Atc 'SELECT max(version) FROM _sqlx_migrations'
./deploy.sh back-office:2222222
docker compose exec db psql -U postgres -d back_office -Atc 'SELECT max(version) FROM _sqlx_migrations'
curl -s -D - -o /dev/null http://127.0.0.1:8080/health | grep -iE '^(HTTP|back-office-version)' | tr -d '\r'
DEPLOY_WAIT=20 ./deploy.sh back-office:3333333; echo "exit $?"
curl -s -D - -o /dev/null http://127.0.0.1:8080/health | grep -i '^back-office-version' | tr -d '\r'
./deploy.sh --rollback
curl -s -D - -o /dev/null http://127.0.0.1:8080/health | grep -i '^back-office-version' | tr -d '\r'
docker compose exec db psql -U postgres -d back_office -Atc 'SELECT max(version) FROM _sqlx_migrations'
cat releases
./deploy.sh 'back-office:2222222; rm -rf /'; echo "exit $?"
@ docker compose down -v > /dev/null 2>&1; docker image rm back-office:1111111 back-office:2222222 back-office:3333333 > /dev/null 2>&1; true
