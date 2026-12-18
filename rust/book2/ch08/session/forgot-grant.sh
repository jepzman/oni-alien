@ cd $WORKSHOP_RUST
@ cp crates/pos-till/capabilities/default.json crates/pos-till/default.json.saved
sed -i '/"allow-hardware-info"/d; s/"allow-day-summary",/"allow-day-summary"/' crates/pos-till/capabilities/default.json
cargo test --quiet -p pos-till the_page_may 2>&1 | grep -A3 panicked
@ cp crates/pos-till/default.json.saved crates/pos-till/capabilities/default.json && rm crates/pos-till/default.json.saved
