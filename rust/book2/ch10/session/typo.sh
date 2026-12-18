@ cd $WORKSHOP_RUST
@ cp crates/pos-till-slint/ui/till.slint crates/pos-till-slint/till.slint.saved
sed -i 's/Total  ₱\\{TillData.total}/Total  ₱\\{TillData.totl}/' crates/pos-till-slint/ui/till.slint
! cargo build --quiet -p pos-till-slint
@ cp crates/pos-till-slint/till.slint.saved crates/pos-till-slint/ui/till.slint && rm crates/pos-till-slint/till.slint.saved
