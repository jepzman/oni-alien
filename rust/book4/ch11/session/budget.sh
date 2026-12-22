@ cd $WORKSHOP_RUST
cargo run -q --release -p budget -- check budget.toml --only back --only checkout --only sale
cargo run -q --release -p budget -- check budget.toml --only till --require; echo "exit status: $?"
cargo bloat --release -p pos-till --bin pos-till --crates -n 12 2>/dev/null | grep -v '^Note\|^$'
