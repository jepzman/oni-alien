@ cp -r "$WORKSHOP_RUST/crates/pos-till/ui" ui && rm -rf ui/node_modules ui/dist && ln -s "$WORKSHOP_RUST/crates/pos-till/ui/node_modules" ui/node_modules
sed -i 's/sales: number/sales: bigint/' ui/src/lib/bindings/DaySummary.ts
! npm run check --prefix ui
