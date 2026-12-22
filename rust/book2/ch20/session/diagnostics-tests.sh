@ cd $WORKSHOP_RUST
cargo test -p pos-till diagnostics 2>/dev/null | grep -E "^test |^test result: ok. [1-9]" | sort
