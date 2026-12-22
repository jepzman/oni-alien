#[derive(Debug)]
enum TaxTreatment {
    Vatable,
}

#[derive(Debug)]
struct Product {
    name: String,
    price_centavos: i64,
    treatment: TaxTreatment,
}

fn main() {
    let tea = Product { name: String::from("Calamansi tea"), price_centavos: 9_000 };
    println!("{tea:?}");
}
