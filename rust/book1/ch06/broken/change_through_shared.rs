struct Cart {
    lines: Vec<String>,
}

fn add_line(cart: &Cart, line: String) {
    cart.lines.push(line);
}

fn main() {
    let cart = Cart { lines: Vec::new() };
    add_line(&cart, String::from("Cappuccino 12 oz"));
    println!("{}", cart.lines.len());
}
