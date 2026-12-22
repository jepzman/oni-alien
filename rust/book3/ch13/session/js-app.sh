@ cd $WORKSHOP_RUST
cargo build --quiet -p book3-ch13 --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir book3/ch13/web/pkg target/wasm32-unknown-unknown/release/book3_ch13.wasm
cd book3/ch13/web
@ npm ci --silent --no-audit --no-fund
npx tsc --noEmit && echo "types check"
! npx tsc -p broken
npx vite build 2>&1 | grep -E 'kB'
@ python3 -m http.server 3093 --bind 127.0.0.1 --directory ../../../target/book3-ch13-dist > /dev/null 2>&1 & echo $! > ../../../target/book3-ch13.pid; sleep 1
node ../drive.cjs http://127.0.0.1:3093/
@ kill $(cat ../../../target/book3-ch13.pid)
