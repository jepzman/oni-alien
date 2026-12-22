trait Priced {
    fn price(&self) -> i64;
}

struct Voucher {
    value: i64,
}

fn total<T: Priced>(items: &[T]) -> i64 {
    let mut sum = 0;
    for item in items {
        sum += item.price();
    }
    sum
}

fn main() {
    let vouchers = [Voucher { value: 10_000 }];
    println!("{}", total(&vouchers));
    println!("{}", vouchers[0].value);
}
