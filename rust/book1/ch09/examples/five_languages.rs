//! Appendix A · the line total from "one function, five languages".
// ANCHOR: rust
fn line_total(unit_centavos: i64, typed: &str) -> Result<i64, String> {
    let quantity: u32 = typed
        .trim()
        .parse()
        .map_err(|_| format!("{typed} is not a quantity"))?;
    if quantity == 0 {
        return Err(format!("{typed} is not a quantity"));
    }
    Ok(unit_centavos * i64::from(quantity))
}
// ANCHOR_END: rust

fn main() {
    // ANCHOR: main
    for typed in ["2", " 3 ", "0", "-1", "two"] {
        println!("{typed:>5?} → {:?}", line_total(15_000, typed));
    }
    // ANCHOR_END: main
}
