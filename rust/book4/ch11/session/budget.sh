@ cd $WORKSHOP_RUST
cargo run -q --release -p budget -- check budget.toml --only back --only checkout --only sale
cargo run -q --release -p budget -- check budget.toml --only till --require; echo "exit status: $?"
