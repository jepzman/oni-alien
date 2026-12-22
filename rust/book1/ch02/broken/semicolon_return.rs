fn line_total(unit_centavos: i64, quantity: i64) -> i64 {
    unit_centavos * quantity;
}

fn main() {
    println!("{}", line_total(15_000, 2));
}
