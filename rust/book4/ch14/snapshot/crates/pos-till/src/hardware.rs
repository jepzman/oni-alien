//! The till's hardware: a receipt printer that speaks ESC/POS, and the cash drawer wired through it.
//! Behind a trait, so the till runs the same with a real printer, a simulated one, or one in a test.
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

// ANCHOR: escpos
/// ESC/POS: the command language of most receipt printers. A few bytes are enough for a receipt.
pub mod escpos {
    /// ESC @: reset the printer to its defaults.
    pub const INIT: &[u8] = &[0x1B, b'@'];
    /// GS V 66 0: feed the paper and cut it (partial cut).
    pub const CUT: &[u8] = &[0x1D, b'V', 66, 0];
    /// ESC p 0 25 250: pulse drawer pin 2 for 50 ms, then wait 500 ms. The cash drawer opens.
    pub const OPEN_DRAWER: &[u8] = &[0x1B, b'p', 0, 25, 250];

    /// The bytes for one receipt: reset, the text (one line per line, LF endings), cut, and optionally open the drawer.
    pub fn receipt(text: &str, open_drawer: bool) -> Vec<u8> {
        let mut bytes = INIT.to_vec();
        for line in text.lines() {
            bytes.extend(
                line.chars()
                    .map(|c| if c.is_ascii() { c as u8 } else { b'?' }),
            );
            bytes.push(b'\n');
        }
        bytes.extend(CUT);
        if open_drawer {
            bytes.extend(OPEN_DRAWER);
        }
        bytes
    }
}
// ANCHOR_END: escpos

// ANCHOR: trait
/// Anything that can print a receipt's bytes.
pub trait Printer: Send {
    fn print(&mut self, bytes: &[u8]) -> io::Result<()>;
    fn describe(&self) -> String;
}

/// A printer that appears as a file: /dev/usb/lp0 on Linux, a serial port, or a plain file for testing.
pub struct DevicePrinter {
    pub path: PathBuf,
}

impl Printer for DevicePrinter {
    fn print(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut device = OpenOptions::new()
            .append(true)
            .create(false)
            .open(&self.path)?;
        device.write_all(bytes)?;
        device.flush()
    }

    fn describe(&self) -> String {
        format!("printer at {}", self.path.display())
    }
}

/// No printer: takes as long as a real one, and keeps the last job so it can be checked.
pub struct SimulatedPrinter {
    pub delay: Duration,
    pub last_job: Vec<u8>,
}

impl Printer for SimulatedPrinter {
    fn print(&mut self, bytes: &[u8]) -> io::Result<()> {
        std::thread::sleep(self.delay);
        self.last_job = bytes.to_vec();
        Ok(())
    }

    fn describe(&self) -> String {
        "simulated printer".to_string()
    }
}
// ANCHOR_END: trait

// ANCHOR: settings
/// The till's settings, from settings.json in its config folder. Missing file: the defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// "simulated", or the path of the printer device.
    pub printer: String,
    /// 32 columns for 58 mm paper, 42 or 48 for 80 mm.
    pub receipt_width: usize,
    /// Pulse the cash drawer after printing each receipt.
    pub open_drawer: bool,
    /// Where to send sales (Book 4, chapter 4); none: keep them in the outbox.
    pub sync: Option<crate::sync::SyncSettings>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            printer: "simulated".into(),
            receipt_width: 32,
            open_drawer: true,
            sync: None,
        }
    }
}

impl Settings {
    pub fn load(path: &std::path::Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn printer(&self) -> Box<dyn Printer> {
        match self.printer.as_str() {
            "simulated" => Box::new(SimulatedPrinter {
                delay: Duration::from_millis(1_500),
                last_job: Vec::new(),
            }),
            path => Box::new(DevicePrinter { path: path.into() }),
        }
    }
}
// ANCHOR_END: settings

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn a_receipt_is_init_text_cut_and_drawer() {
        let bytes = escpos::receipt("TOTAL  385.00\n₱ sign", true);
        assert!(bytes.starts_with(&[0x1B, b'@']));
        assert!(bytes.windows(14).any(|w| w == b"TOTAL  385.00\n"));
        assert!(bytes.windows(7).any(|w| w == b"? sign\n")); // not in the printer's code page: replaced
        assert!(bytes.ends_with(&[0x1D, b'V', 66, 0, 0x1B, b'p', 0, 25, 250]));
    }

    #[test]
    fn a_device_printer_writes_the_bytes_and_reports_a_missing_device() {
        let path = std::env::temp_dir().join(format!("till-printer-{}.bin", std::process::id()));
        std::fs::write(&path, b"").unwrap();
        let mut printer = DevicePrinter { path: path.clone() };
        printer.print(b"hello").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");
        std::fs::remove_file(&path).unwrap();
        assert!(printer.print(b"again").is_err()); // the "printer" is gone: an error, not a panic
    }

    #[test]
    fn settings_have_safe_defaults() {
        let s: Settings = serde_json::from_str(r#"{ "receiptWidth": 42 }"#).unwrap();
        assert_eq!(
            s,
            Settings {
                receipt_width: 42,
                ..Settings::default()
            }
        );
        assert_eq!(
            Settings::load(std::path::Path::new("/no/such/file")),
            Settings::default()
        );
    }
    // ANCHOR_END: tests
}
