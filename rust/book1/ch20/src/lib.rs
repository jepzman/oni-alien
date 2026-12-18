//! Book 1, Chapter 20 · unsafe code wrapped in a safe API.

// ANCHOR: safe_wrapper
/// The sum of the amounts at the given positions, or None if any position is out of range.
///
/// Checks every index once up front, then reads without bounds checks. The unsafe block is
/// sound because of that check, and the function's callers can't break it: they only see a safe API.
pub fn sum_at(amounts: &[i64], positions: &[usize]) -> Option<i64> {
    if positions.iter().any(|&p| p >= amounts.len()) {
        return None;
    }
    let mut total = 0;
    for &p in positions {
        // SAFETY: every `p` was checked above to be less than `amounts.len()`.
        total += unsafe { *amounts.get_unchecked(p) };
    }
    Some(total)
}
// ANCHOR_END: safe_wrapper

// ANCHOR: ffi
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    /// From the C standard library: the length of a NUL-terminated string.
    fn strlen(text: *const c_char) -> usize;
    /// `abs` can't misuse memory, so it is declared `safe` and needs no unsafe block to call.
    safe fn abs(value: i32) -> i32;
}

/// The length of a C string, through C's own strlen.
pub fn c_length(text: &CStr) -> usize {
    // SAFETY: a &CStr always points to a valid, NUL-terminated string that outlives this call.
    unsafe { strlen(text.as_ptr()) }
}

pub fn c_abs(value: i32) -> i32 {
    abs(value)
}
// ANCHOR_END: ffi

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn sums_only_valid_positions() {
        let amounts = [15_000, 8_500, 39_500];
        assert_eq!(sum_at(&amounts, &[0, 2]), Some(54_500));
        assert_eq!(sum_at(&amounts, &[0, 3]), None); // 3 is out of range: no unsafe read happens
    }

    #[test]
    fn calls_into_c() {
        assert_eq!(c_length(c"Kape't Tinapay"), 14);
        assert_eq!(c_abs(-38_500), 38_500);
    }
    // ANCHOR_END: tests
}
