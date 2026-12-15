mkdir shop
cd shop
@ printf '[workspace]\nresolver = "3"\nmembers = []\n' > Cargo.toml
cat Cargo.toml
cargo new --lib --quiet pos-core
cargo new --quiet pos-cli
cat Cargo.toml
cd pos-cli
cargo add --path ../pos-core
cat Cargo.toml
cd ..
cargo build
ls target/debug/pos-cli
