struct Product {
    name: String,
    price_centavos: i64,
}

fn cheaper(a: &Product, b: &Product) -> &Product {
    if b.price_centavos < a.price_centavos { b } else { a }
}

fn main() {
    let tea = Product { name: String::from("Calamansi tea"), price_centavos: 9_000 };
    let coffee = Product { name: String::from("Cappuccino 12 oz"), price_centavos: 15_000 };
    println!("{}", cheaper(&tea, &coffee).name);
}
