cargo new --quiet receipt
cd receipt
sed -i 's/println!/printn!/' src/main.rs
cat src/main.rs
! cargo run
