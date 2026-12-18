@ cd $WORKSHOP_RUST
cargo test -p pos-till 2>/dev/null | grep -E "update|^test result: ok. [1-9]" | sort
