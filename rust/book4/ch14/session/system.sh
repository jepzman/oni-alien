@ cd $WORKSHOP_RUST
for c in crates/*/; do printf '%-16s %6s lines of Rust\n' "$(basename $c)" "$(find $c -name '*.rs' -not -path '*/target/*' -not -path '*/gen/*' -not -path '*/node_modules/*' | xargs cat | wc -l)"; done
find crates -name '*.rs' -not -path '*/target/*' -not -path '*/gen/*' -not -path '*/node_modules/*' | xargs cat | wc -l
SQLX_OFFLINE=true cargo test $(ls crates | sed "s/^/-p /") -- --list 2>/dev/null | grep -c ": test$"
ls crates/back-office/migrations crates/pos-till/migrations | grep -c '\.sql$'
ls crates/pos-protocol/tests/golden | wc -l
