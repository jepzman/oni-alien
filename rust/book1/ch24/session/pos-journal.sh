@ cargo build --quiet --manifest-path "$WORKSHOP_RUST/Cargo.toml" -p pos-cli && mkdir -p bin && ln -sf "$WORKSHOP_RUST/target/debug/pos" bin/pos
pos invoice --senior --journal | tail -7
