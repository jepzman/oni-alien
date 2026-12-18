@ cd $WORKSHOP_RUST
@ mv crates/back-office/.sqlx crates/back-office/sqlx.saved
@ touch crates/back-office/src/db.rs
cargo build --quiet -p back-office 2>&1 | grep -m1 -A3 '^error'
@ mv crates/back-office/sqlx.saved crates/back-office/.sqlx
@ touch crates/back-office/src/db.rs
