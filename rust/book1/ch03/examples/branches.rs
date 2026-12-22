//! Chapter 3 · if as an expression.
fn main() {
    let total = 61_500; // centavos
    // ANCHOR: if
    let size = if total >= 100_000 {
        "large"
    } else if total >= 50_000 {
        "medium"
    } else {
        "small"
    };
    println!("a {size} sale");
    // ANCHOR_END: if

    // ANCHOR: marker
    let vat_exempt = true;
    let marker = if vat_exempt { 'E' } else { 'V' };
    println!("printed after the amount: {marker}");
    // ANCHOR_END: marker
}
