@ cd $WORKSHOP_RUST/book3/ch09
trunk build --release 2>&1 | grep -o 'INFO success'
for f in index.html price-page.js price-page_bg.wasm; do printf '%-20s %6s bytes\n' $f $(stat -c %s ../../target/book3-ch09-dist/$f); done
gzip -9 -c ../../target/book3-ch09-dist/price-page_bg.wasm | wc -c
@ python3 -m http.server 3090 --bind 127.0.0.1 --directory ../../target/book3-ch09-dist > /dev/null 2>&1 & echo $! > ../../target/book3-ch09.pid; sleep 1
node js/drive.cjs http://127.0.0.1:3090/
@ kill $(cat ../../target/book3-ch09.pid)
