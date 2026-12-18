cargo new --quiet receipt
cd receipt
cargo build --release
ls -lh target/release/receipt | awk '{print $5, $9}'
./target/release/receipt
