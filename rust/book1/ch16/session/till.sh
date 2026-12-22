@ cargo build --quiet --manifest-path "$WORKSHOP_RUST/Cargo.toml" -p b1-ch16 && mkdir -p bin && ln -s "$WORKSHOP_RUST/target/debug/till" bin/till
@ printf 'barcode,name,price_centavos\n4801234567897,Ground coffee 250 g,39500\n4800001112223,"Tablea, 100 g",12000\n' > prices.csv
till --help
till ring --help
cat prices.csv
till check 4801234567897
till ring --prices prices.csv 4801234567897 4800001112223:2
till ring --prices prices.csv --json 4800001112223:2
