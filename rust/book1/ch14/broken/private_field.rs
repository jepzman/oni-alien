mod catalogue {
    use std::collections::HashMap;

    pub struct Catalogue {
        by_barcode: HashMap<u64, i64>,
    }

    impl Catalogue {
        pub fn new() -> Catalogue {
            Catalogue { by_barcode: HashMap::new() }
        }
    }
}

fn main() {
    let mut catalogue = catalogue::Catalogue::new();
    catalogue.by_barcode.insert(4_801_234_567_898, 39_500);
}
