@ cd $WORKSHOP_RUST
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner cargo test -p book3-ch09 --target wasm32-unknown-unknown --test in_node 2>&1 | grep -v -E "^ +(Compiling|Finished)" | sed -E "s/in_node-[0-9a-f]+/in_node-…/"
