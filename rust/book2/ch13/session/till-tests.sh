@ cd $WORKSHOP_RUST
cargo test -p pos-till 2>/dev/null | grep -E "^test tests::|^test result: ok. [1-9]" | sort
