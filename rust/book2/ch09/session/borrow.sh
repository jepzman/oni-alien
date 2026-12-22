@ cd $WORKSHOP_RUST
@ cp crates/pos-till-egui/src/main.rs crates/pos-till-egui/main.rs.saved
@ sed -i 's/let next_customer = ui.button("Next customer").clicked();/if ui.button("Next customer").clicked() { self.receipt = None; }/; s/if next_customer {/if false {/' crates/pos-till-egui/src/main.rs
! cargo build --quiet -p pos-till-egui
@ cp crates/pos-till-egui/main.rs.saved crates/pos-till-egui/src/main.rs && rm crates/pos-till-egui/main.rs.saved
