cargo new --quiet till
cd till
@ printf 'use std::cell::RefCell;\n\nfn main() {\n    let stock = RefCell::new(vec![2_u32, 5]);\n    let looking = stock.borrow();\n    stock.borrow_mut().push(1);\n    println!("{:?}", looking);\n}\n' > src/main.rs
cat src/main.rs
! cargo run --quiet
