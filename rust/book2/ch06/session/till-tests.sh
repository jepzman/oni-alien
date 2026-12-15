@ cd $WORKSHOP_RUST
cargo test -p pos-till 2>/dev/null | grep -E "^test |^test result" | sort
