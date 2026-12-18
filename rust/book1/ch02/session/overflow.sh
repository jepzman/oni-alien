cargo new --quiet overflow
cd overflow
@ printf 'fn add_stock(on_hand: u8, received: u8) -> u8 {\n    on_hand + received\n}\n\nfn main() {\n    println!("{}", add_stock(250, 10));\n}\n' > src/main.rs
cat src/main.rs
! cargo run --quiet
cargo run --quiet --release
