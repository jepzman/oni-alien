cargo new --quiet label
cd label
@ printf 'fn main() {\n    let price = String::from("₱75");\n    let sign = &price[0..1];\n    println!("{sign}");\n}\n' > src/main.rs
cat src/main.rs
! cargo run --quiet
