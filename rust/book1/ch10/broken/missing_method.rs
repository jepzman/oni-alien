trait Tender {
    fn label(&self) -> String;
    fn amount(&self) -> i64;
}

struct Voucher {
    code: u32,
    value: i64,
}

impl Tender for Voucher {
    fn label(&self) -> String {
        format!("Voucher {}", self.code)
    }
}

fn main() {
    let v = Voucher { code: 7, value: 10_000 };
    println!("{} {}", v.label(), v.value);
}
