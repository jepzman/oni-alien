@ cp -r "$WORKSHOP_RUST/crates/pos-till/ui" ui && rm -rf ui/node_modules ui/dist && ln -s "$WORKSHOP_RUST/crates/pos-till/ui/node_modules" ui/node_modules
sed -i 's/vatAmount/vatDue/' ui/src/lib/bindings/CartView.ts
grep -o "vat[A-Za-z]*" ui/src/lib/bindings/CartView.ts
! npm run check --prefix ui
