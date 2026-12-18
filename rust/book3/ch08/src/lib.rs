//! Book 3, chapter 8: the till's arithmetic in a WebAssembly module, with no glue code at all.
//!
//! Built for the browser with `cargo build -p book3-ch08 --target wasm32-unknown-unknown --release`. Every export
//! below is an `extern "C"` function the module offers to whoever loads it; `js/run.mjs` loads it in Node and calls
//! them by hand, which is the work wasm-bindgen does for you from chapter 9 on.

use pos_core::{Money, TaxRules};

// ANCHOR: vat
/// The VAT inside a VAT-inclusive price, both in centavos. Only numbers cross: nothing else to arrange.
#[unsafe(no_mangle)]
pub extern "C" fn vat_in(gross_centavos: i64) -> i64 {
    let rules = TaxRules::philippines_2026();
    rules.vat_in(Money::centavos(gross_centavos)).as_centavos()
}
// ANCHOR_END: vat

// ANCHOR: memory
/// Reserves `len` bytes in the module's memory and returns where they start, so the host can write text there.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf); // the host owns it now, until it calls dealloc
    ptr
}

/// Gives back bytes reserved with `alloc`.
///
/// # Safety
/// `ptr` and `len` must come from one call to `alloc`, and be given back once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// What `parse_money` returns for text that isn't an amount: no amount the shop handles comes near it.
pub const NOT_AN_AMOUNT: i64 = i64::MIN;

/// Reads an amount as a cashier types it ("1,234.50"), from `len` UTF-8 bytes at `ptr`, into centavos.
///
/// # Safety
/// `ptr` must point to `len` readable bytes inside the module's memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parse_money(ptr: *const u8, len: usize) -> i64 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    match std::str::from_utf8(bytes).map(Money::parse) {
        Ok(Ok(money)) => money.as_centavos(),
        _ => NOT_AN_AMOUNT,
    }
}
// ANCHOR_END: memory

// ANCHOR: sandbox
/// Tries to read a file. In a browser there is no file system to reach: std's file functions are there, and fail.
#[unsafe(no_mangle)]
pub extern "C" fn can_read_files() -> i32 {
    match std::fs::read("Cargo.toml") {
        Ok(_) => 1,
        Err(_) => 0,
    }
}

/// Asks for the time. wasm32-unknown-unknown has no clock either, and this one panics: a panic in Wasm stops the
/// module with a trap, which the host sees as an exception.
#[unsafe(no_mangle)]
pub extern "C" fn seconds_since_1970() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
// ANCHOR_END: sandbox

// ANCHOR: import
// The only way out of the sandbox: functions the host hands in when it loads the module, here "shop"."log".
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "shop")]
unsafe extern "C" {
    #[link_name = "log"]
    fn host_log(ptr: *const u8, len: usize);
}

fn log(text: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        host_log(text.as_ptr(), text.len())
    };
    #[cfg(not(target_arch = "wasm32"))]
    println!("{text}");
}

/// Checks a whole sale's VAT, and tells the host about it through the one function it was given.
#[unsafe(no_mangle)]
pub extern "C" fn check_receipt(gross_centavos: i64, vat_centavos: i64) -> i32 {
    let expected = vat_in(gross_centavos);
    let ok = expected == vat_centavos;
    let message = if ok {
        format!("VAT checked: {}", Money::centavos(vat_centavos))
    } else {
        format!(
            "VAT is {}, expected {}",
            Money::centavos(vat_centavos),
            Money::centavos(expected)
        )
    };
    log(&message);
    ok as i32
}
// ANCHOR_END: import

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_of_a_112_peso_sale_is_12_pesos() {
        assert_eq!(vat_in(11_200), 1_200);
    }

    #[test]
    fn money_crosses_as_bytes() {
        let text = "1,234.50";
        let ptr = alloc(text.len());
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len());
            assert_eq!(parse_money(ptr, text.len()), 123_450);
            dealloc(ptr, text.len());
        }
    }

    #[test]
    fn text_that_is_not_an_amount() {
        let text = "twelve";
        assert_eq!(
            unsafe { parse_money(text.as_ptr(), text.len()) },
            NOT_AN_AMOUNT
        );
    }

    #[test]
    fn native_builds_can_read_files() {
        // Built for this machine, the same function reads the crate's own Cargo.toml (tests run in the crate's
        // folder): the sandbox belongs to the target, not to Rust.
        assert_eq!(can_read_files(), 1);
    }
}
