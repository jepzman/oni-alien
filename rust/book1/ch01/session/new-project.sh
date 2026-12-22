cargo new receipt
cd receipt
find . -path ./.git -prune -o -type f -print | sort
cat Cargo.toml
cat src/main.rs
cargo run
