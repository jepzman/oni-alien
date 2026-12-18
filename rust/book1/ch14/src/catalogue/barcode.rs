//! EAN-13 barcodes (Chapter 4), now in a module of their own.

// ANCHOR: barcode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Barcode(pub u64);

impl Barcode {
    pub fn is_valid(self) -> bool {
        if self.0 > 9_999_999_999_999 {
            return false;
        }
        let mut rest = self.0 / 10;
        let mut sum = 0;
        for position in 0..12 {
            let digit = rest % 10;
            rest /= 10;
            sum += if position % 2 == 0 { digit * 3 } else { digit };
        }
        (10 - sum % 10) % 10 == self.0 % 10
    }
}
// ANCHOR_END: barcode
