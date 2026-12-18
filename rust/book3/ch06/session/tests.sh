@ cd $WORKSHOP_RUST
SQLX_OFFLINE=true DATABASE_URL=postgres://workshop:workshop@127.0.0.1/postgres cargo test -p back-office -- --include-ignored 2>&1 | grep -E "^test |Running|^test result: ok. [1-9]" | sed -E 's/ \(.*\)$//'
