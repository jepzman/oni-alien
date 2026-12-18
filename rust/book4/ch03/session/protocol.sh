@ cd $WORKSHOP_RUST
cargo tree -i pos-protocol -e normal --depth 1 -p pos-till -p back-office -p pos-till-egui -p pos-till-slint
cargo test -q -p pos-protocol --test golden 2>&1 | grep 'test result'
SQLX_OFFLINE=true cargo test -q -p back-office --test contract 2>&1 | grep 'test result'
sed -i 's/    pub amount_due: String,/    #[serde(rename = "total")]\n    pub amount_due: String,/' crates/pos-protocol/src/lib.rs
cargo test -q -p pos-protocol --test golden -- --test-threads=1 2>&1 | grep -oE '[a-z-]+\.json no longer matches.*|missing field `[a-z_]+`'
