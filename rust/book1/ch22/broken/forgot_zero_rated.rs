#[derive(Clone, Copy)]
enum TaxTreatment {
    Vatable,
    Exempt,
    ZeroRated,
}

fn receipt_marker(treatment: TaxTreatment) -> char {
    match treatment {
        TaxTreatment::Vatable => 'V',
        TaxTreatment::Exempt => 'E',
    }
}

fn main() {
    println!("{}", receipt_marker(TaxTreatment::ZeroRated));
}
