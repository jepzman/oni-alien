@ cd $WORKSHOP_RUST
cargo build --quiet -p book3-ch08 --target wasm32-unknown-unknown
cargo build --quiet -p book3-ch08 --target wasm32-unknown-unknown --release
cargo build --quiet -p book3-ch08 --target wasm32-unknown-unknown --profile wasm-small
for p in debug release wasm-small; do printf '%-11s %9s bytes\n' $p $(stat -c %s target/wasm32-unknown-unknown/$p/book3_ch08.wasm); done
gzip -9 -c target/wasm32-unknown-unknown/wasm-small/book3_ch08.wasm | wc -c
wasm-tools objdump target/wasm32-unknown-unknown/release/book3_ch08.wasm | grep -E 'code|data|custom "name"' | cut -c1-20,60-
