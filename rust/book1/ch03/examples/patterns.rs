//! Chapter 3 · match: values, ranges, tuples and guards.
fn describe(marker: char) -> &'static str {
    // ANCHOR: char
    match marker {
        'V' => "VATable",
        'E' => "VAT-exempt",
        'Z' => "zero-rated",
        _ => "unknown",
    }
    // ANCHOR_END: char
}

// ANCHOR: tiers
fn bulk_discount_percent(quantity: u32) -> u32 {
    match quantity {
        0..=9 => 0,
        10..=49 => 5,
        50.. => 10,
    }
}
// ANCHOR_END: tiers

// ANCHOR: tuple
fn line_rule(senior: bool, vatable: bool, quantity: u32) -> &'static str {
    match (senior, vatable) {
        (true, true) => "remove VAT, then 20% off",
        (true, false) => "20% off",
        (false, _) if quantity >= 10 => "bulk price",
        (false, _) => "shelf price",
    }
}
// ANCHOR_END: tuple

fn main() {
    for m in ['V', 'E', 'Z', 'x'] {
        println!("{m}: {}", describe(m));
    }
    for q in [1, 12, 60] {
        println!("{q} items: {}% off", bulk_discount_percent(q));
    }
    println!("{}", line_rule(true, true, 1));
    println!("{}", line_rule(false, true, 12));
}
