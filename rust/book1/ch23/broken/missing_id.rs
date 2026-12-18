#[derive(Debug)]
enum DiscountKind {
    SeniorCitizen,
}

#[derive(Debug)]
struct Discount {
    kind: DiscountKind,
    holder_name: String,
    id_no: String,
}

fn main() {
    let discount = Discount { kind: DiscountKind::SeniorCitizen, holder_name: String::from("Lourdes M. Reyes") };
    println!("{discount:?}");
}
