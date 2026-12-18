#[derive(Debug)]
enum SaleError {
    ZeroQuantity,
}

fn parse_quantity(typed: &str) -> Result<u32, SaleError> {
    let quantity = typed.parse::<u32>()?;
    if quantity == 0 {
        return Err(SaleError::ZeroQuantity);
    }
    Ok(quantity)
}

fn main() {
    println!("{:?}", parse_quantity("3"));
}
