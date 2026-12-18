@ cd $WORKSHOP_RUST
cargo test -q -p pos-core dates 2>&1 | grep 'test result'
@ printf '\npub fn first_byte(bytes: &[u8]) -> u8 {\n    unsafe { *bytes.as_ptr() }\n}\n' >> crates/pos-core/src/money.rs
cargo build -q -p pos-core 2>&1 | grep -B2 -A14 '^error: usage of an .unsafe. block'
