fn shelf_label(name: &str, price_centavos: i64) -> &str {
    let label = format!("{name} ₱{}", price_centavos / 100);
    &label
}

fn main() {
    println!("{}", shelf_label("Calamansi tea", 9_000));
}
