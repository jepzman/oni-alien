@ cd $WORKSHOP_RUST
cargo tree -p pos-till -e normal --prefix none | sed 's/ (.*//' | sort -u | wc -l
cargo tree -p pos-till-logic -e normal --prefix none | sed 's/ (.*//' | sort -u | wc -l
cargo test -q -p pos-till-logic readings 2>&1 | grep 'test result' | head -n 1
sed -i 's/valid().map(amount)/sold.iter().map(amount)/' crates/pos-till-logic/src/readings.rs
cargo test -q -p pos-till-logic grand_total 2>&1 | grep -A5 'minimal failing input'
