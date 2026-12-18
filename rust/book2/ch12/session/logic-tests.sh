@ cd $WORKSHOP_RUST
cargo test -p pos-till-logic 2>/dev/null | grep -E "^test |^test result" | sort
