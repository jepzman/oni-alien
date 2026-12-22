mod rounding {
    fn mul_ratio(value: i64, numerator: i64, denominator: i64) -> i64 {
        (value * numerator + denominator / 2) / denominator
    }
}

fn main() {
    println!("{}", rounding::mul_ratio(15_000, 12, 112));
}
