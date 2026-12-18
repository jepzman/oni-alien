@ cd $WORKSHOP_RUST
@ cp crates/pos-till-slint/build.rs crates/pos-till-slint/build.rs.saved
sed -i 's/with_debug_info(debug)/with_debug_info(false)/' crates/pos-till-slint/build.rs
cargo test --quiet -p pos-till-slint 2>&1 | grep -A1 panicked
@ cp crates/pos-till-slint/build.rs.saved crates/pos-till-slint/build.rs && rm crates/pos-till-slint/build.rs.saved
