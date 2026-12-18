@ cd $WORKSHOP_RUST
cargo test -p back-office 2>/dev/null | grep -E "^test |^test result: ok. [1-9]" | sort
