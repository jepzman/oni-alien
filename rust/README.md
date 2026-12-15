# The Rust Workshop: the POS system

The working point-of-sale system that Series 7 (*The Rust Workshop*, plan in `docs/PLAN-rust.md`) builds chapter by
chapter. Philippine pesos, VAT and BIR invoicing; rules and sources in `docs/pos-reference.md`.

**A teaching system, not BIR-accredited.** Don't use it for real sales: a POS must be registered with the BIR, and
several invoice rules are still marked "to verify" in the reference.

| Crate | What |
| --- | --- |
| `pos-core` | money in centavos, tax rules as data, the invoice (checks, serial numbers, VAT breakdown, senior citizen / PWD discount) and its printed layout. No I/O, no dependencies |
| `pos-cli` | the `pos` command |

```bash
cargo test
```

```bash
cargo run -p pos-cli -- invoice --senior
```

```bash
cargo run -p pos-cli -- invoice --business --width 32
```

Options: `--width 32|42|48` (58 mm or 80 mm paper), `--senior` (senior citizen discount), `--business` (a business
buyer with a sale over ₱1,000), `--non-vat` (a non-VAT seller).

Checks before a commit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
