struct Product {
    name: String,
}

struct ReceiptLine<'a> {
    product: &'a Product,
    quantity: u32,
}

fn main() {
    let line;
    {
        let special = Product { name: String::from("Halo-halo, today only") };
        line = ReceiptLine { product: &special, quantity: 1 };
    } // `special` is dropped here
    println!("{} x {}", line.quantity, line.product.name);
}
