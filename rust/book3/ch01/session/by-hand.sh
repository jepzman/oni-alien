@ cd $WORKSHOP_RUST
@ cargo build --quiet -p book3-ch01
@ target/debug/by-hand > /dev/null 2>&1 & echo $! > target/by-hand.pid; sleep 1
printf 'GET / HTTP/1.1\r\nHost: localhost\r\n\r\n' | nc -q 1 127.0.0.1 3001
curl -si http://127.0.0.1:3001/menu
@ kill $(cat target/by-hand.pid)
