@ cd $WORKSHOP_RUST
cargo build --quiet -p book3-ch09 --lib --target wasm32-unknown-unknown --release
wasm-bindgen --version
wasm-bindgen --target web --out-dir target/book3-ch09-pkg target/wasm32-unknown-unknown/release/book3_ch09.wasm
ls target/book3-ch09-pkg
sed -n '/^export class/,/^export function parseMoney/p' target/book3-ch09-pkg/book3_ch09.d.ts | grep -v '^ *\(/\?\*\|//\)'
node book3/ch09/js/use.mjs target/book3-ch09-pkg 2>&1 | sed -E 's/\[[0-9]{4}-[0-9]{2}\]/[yyyy-mm]/'
