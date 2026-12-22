cargo new --quiet past-the-end
cd past-the-end
@ printf 'fn main() {\n    let amounts = [15_000_i64, 8_500, 39_500];\n    let start = amounts.as_ptr();\n    let mut total = 0;\n    for i in 0..=amounts.len() {\n        // "SAFETY": i is always in range (it is not: the loop runs one step too far)\n        total += unsafe { *start.add(i) };\n    }\n    println!("{total}");\n}\n' > src/main.rs
@ cargo +nightly miri setup >/dev/null 2>&1
cat src/main.rs
cargo run --quiet > /dev/null && echo "it ran, printed a total, and nothing complained"
! cargo +nightly miri run --quiet
