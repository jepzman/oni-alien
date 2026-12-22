//! When a message is delivered, when to try again, and when to stop: the outbox's rules, as plain functions.
use crate::Reply;

// ANCHOR: verdict
/// What to do after sending a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The back office has it: 201 posted now, or 200 posted by an earlier attempt whose answer was lost.
    Delivered,
    /// Nothing is wrong with the message: try again later.
    Retry,
    /// The back office refused the message itself; the same bytes will be refused again. A person must look.
    Hold,
}

pub fn verdict(reply: &Reply) -> Verdict {
    match reply {
        Reply::NoAnswer(_) => Verdict::Retry,
        Reply::Answered { status, .. } => match status {
            200 | 201 => Verdict::Delivered,
            // Not about this message: the server is busy or failing (408, 429, 5xx), or the till's token was
            // revoked or rotated (401, 403), which a person fixes in the settings while the sales wait.
            401 | 403 | 408 | 429 | 500..=599 => Verdict::Retry,
            // The till is older than the back office accepts (Book 4, chapter 12): nothing wrong with the message,
            // and once the till is updated it goes through, so it waits rather than going to the review list.
            426 => Verdict::Retry,
            // About this message: malformed, refused or in conflict (400, 404, 409, 415, 422 and the rest).
            _ => Verdict::Hold,
        },
    }
}
// ANCHOR_END: verdict

// ANCHOR: backoff
/// Seconds to wait before attempt `attempts + 1`: 5 s, then doubling, capped at 15 minutes; `jitter` (0 to 1) keeps
/// between half and all of that, so a hundred tills that lost the network together come back spread out.
pub fn backoff(attempts: u32, jitter: f64) -> u64 {
    const FIRST: u64 = 5;
    const CAP: u64 = 15 * 60;
    let full = FIRST
        .saturating_mul(1 << attempts.saturating_sub(1).min(20))
        .min(CAP);
    let jitter = jitter.clamp(0.0, 1.0);
    (full as f64 * (0.5 + jitter / 2.0)).round() as u64
}
// ANCHOR_END: backoff
