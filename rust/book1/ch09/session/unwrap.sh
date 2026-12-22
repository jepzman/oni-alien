cargo new --quiet till
cd till
@ printf 'fn main() {\n    let typed = "two";\n    let quantity: u32 = typed.parse().unwrap();\n    println!("{quantity}");\n}\n' > src/main.rs
cat src/main.rs
! cargo run --quiet
