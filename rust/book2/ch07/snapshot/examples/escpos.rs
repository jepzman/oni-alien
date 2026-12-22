//! Writes the ESC/POS bytes of a sample receipt to standard output, to look at with od or send to a printer.
//!     cargo run -p pos-till --example escpos | od -A d -t x1z | head
use std::io::Write;

use pos_till_lib::hardware::escpos;

fn main() {
    let text = "Kape't Tinapay\nCappuccino 12 oz\n2 x 150.00     300.00 V\nTOTAL          300.00";
    std::io::stdout()
        .write_all(&escpos::receipt(text, true))
        .expect("stdout");
}
