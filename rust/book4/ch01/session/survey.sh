@ cd $WORKSHOP_RUST
cargo tree -i pos-core -e normal --depth 1 -p pos-till -p back-office -p pos-cli -p pos-till-egui -p pos-till-slint
cargo tree -p back-office -e normal -i digest@0.10.7 --depth 1
cargo tree -p back-office -e normal -i sha2@0.10.9 --depth 2
cargo tree -p back-office -e normal -i libsqlite3-sys 2>&1 | head -n 1
cargo tree -p back-office -p pos-till -e normal -i libsqlite3-sys --depth 3
