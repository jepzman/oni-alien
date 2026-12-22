@ cd $WORKSHOP_RUST
SQLX_OFFLINE=true DATABASE_URL=postgres://workshop:workshop@127.0.0.1/postgres cargo test -p back-office -- --include-ignored 2>/dev/null | grep -E "^test |^test result: ok. [1-9]" | sort
cargo test -p back-office 2>/dev/null | grep -E "ignored|^test result: ok. [1-9]" | sort
