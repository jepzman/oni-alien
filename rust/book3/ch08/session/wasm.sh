@ cd $WORKSHOP_RUST
@ rustup target add wasm32-unknown-unknown > /dev/null 2>&1
rustup target list --installed
cargo build --quiet -p book3-ch08 --target wasm32-unknown-unknown --release
wasm-tools print target/wasm32-unknown-unknown/release/book3_ch08.wasm | grep -E '^ +\((import|export|memory)' | sed -E 's/\$_RNv[^ ]+ //'
node book3/ch08/js/run.mjs target/wasm32-unknown-unknown/release/book3_ch08.wasm
