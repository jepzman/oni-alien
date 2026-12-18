@ cargo build --quiet --manifest-path "$WORKSHOP_RUST/Cargo.toml" -p b1-ch16 && mkdir -p bin && ln -sf "$WORKSHOP_RUST/target/debug/till" bin/till
@ printf 'barcode,name,price_centavos\n4801234567897,Ground coffee 250 g,39500\n4800001112223,"Tablea, 100 g",12000\n' > prices.csv
@ printf 'barcode,name,price_centavos\n4801234567897,Ground coffee 250 g,39500\n4800001112223,"Tablea, 100 g",120.00\n' > typed-by-hand.csv
till check 4801234567898; echo "exit code $?"
till ring --prices prices.csv 4809876543217; echo "exit code $?"
till ring --prices prices.csv two; echo "exit code $?"
till ring --prices missing.csv 4801234567897; echo "exit code $?"
till ring --prices typed-by-hand.csv 4801234567897; echo "exit code $?"
till ring --prices prices.csv; echo "exit code $?"
