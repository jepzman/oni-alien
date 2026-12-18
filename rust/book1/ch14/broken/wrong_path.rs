mod catalogue {
    pub mod barcode {
        pub struct Barcode(pub u64);
    }
}

use catalogue::Barcode;

fn main() {
    let _code = Barcode(4_801_234_567_897);
}
