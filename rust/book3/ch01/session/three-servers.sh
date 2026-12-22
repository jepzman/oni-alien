@ cd $WORKSHOP_RUST
@ cargo build --quiet -p book3-ch01
@ for s in with-hyper with-axum; do target/debug/$s > /dev/null 2>&1 & echo $! >> target/servers.pid; done; sleep 1
curl -si http://127.0.0.1:3002/
curl -si http://127.0.0.1:3003/
curl -si http://127.0.0.1:3003/menu
@ kill $(cat target/servers.pid); rm target/servers.pid
