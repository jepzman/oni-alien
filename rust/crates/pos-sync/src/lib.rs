//! The till's outbox (Book 4, chapter 4). A sale is written to the outbox in the same transaction that records it,
//! so a recorded sale is always a sale to send; a background task then drains the outbox: it sends what is due, in
//! order, and decides from each answer whether the message is delivered, must be tried again later, or must wait for
//! a person. Those decisions are here, without I/O: the outbox's storage and the network are ports (chapter 2),
//! implemented by the till with SQLite and HTTP, and in the tests by fakes. The `catalogue` module is the other
//! direction (chapter 5): the back office's product changes, applied by the till when they take effect.
pub mod catalogue;
pub mod field;
pub mod policy;
pub mod review;

pub use policy::{Verdict, backoff, verdict};

// ANCHOR: message
/// What a message is: a sale or a refund, sent to its own endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sale,
    Refund,
}

impl Kind {
    /// The back office's endpoint for this kind of document (Book 3, chapter 15).
    pub fn path(self) -> &'static str {
        match self {
            Kind::Sale => "/v1/sales",
            Kind::Refund => "/v1/refunds",
        }
    }
}

/// One message waiting in the outbox.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub id: i64,
    pub kind: Kind,
    /// The document's number: the invoice or credit memo number.
    pub number: u64,
    /// The JSON body, written when the sale was recorded and never changed: a retry sends the same bytes.
    pub body: String,
    /// How many times it has been sent without being delivered.
    pub attempts: u32,
    /// When it may be sent (Unix seconds): 0 for a new message, later after each failed attempt.
    pub due_at: u64,
}

/// What the network said: an HTTP status and body, or no answer at all.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Answered { status: u16, body: String },
    NoAnswer(String),
}
// ANCHOR_END: message

// ANCHOR: ports
/// Where messages wait: the till's SQLite table, or a Vec in a test. The methods return futures that are `Send`,
/// so a program can drain the outbox on a background task of a multi-threaded runtime; an implementation can
/// still write them as `async fn`.
pub trait Outbox {
    /// Every message neither delivered nor held, oldest first, whether due or not.
    fn waiting(&mut self) -> impl Future<Output = Vec<Message>> + Send;
    fn delivered(&mut self, id: i64, status: u16) -> impl Future<Output = ()> + Send;
    fn retry_at(
        &mut self,
        id: i64,
        attempts: u32,
        at: u64,
        error: &str,
    ) -> impl Future<Output = ()> + Send;
    /// Stops trying: the server refused the message itself, so sending the same bytes again can't help.
    fn hold(&mut self, id: i64, status: u16, problem: &str) -> impl Future<Output = ()> + Send;
}

/// How messages leave: HTTP to the back office, or a script in a test.
pub trait Uplink {
    fn send(&mut self, message: &Message) -> impl Future<Output = Reply> + Send;
}
// ANCHOR_END: ports

/// What one round of draining did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Round {
    pub delivered: usize,
    pub retrying: usize,
    pub held: usize,
}

// ANCHOR: drain
/// One round: sends the waiting messages oldest first, until one isn't due yet at `now` or must be retried. Later
/// messages wait behind it, so they reach the back office in the order they were recorded (a refund after its
/// sale), and when the network or the server is down only one message finds out. `jitter` gives a number from 0
/// to 1 for each retry, so that tills that failed together don't retry together.
pub async fn drain(
    outbox: &mut impl Outbox,
    uplink: &mut impl Uplink,
    now: u64,
    mut jitter: impl FnMut() -> f64,
) -> Round {
    let mut round = Round::default();
    for message in outbox.waiting().await {
        if message.due_at > now {
            break;
        }
        let reply = uplink.send(&message).await;
        match (verdict(&reply), reply) {
            (Verdict::Delivered, Reply::Answered { status, .. }) => {
                outbox.delivered(message.id, status).await;
                round.delivered += 1;
            }
            (Verdict::Hold, Reply::Answered { status, body }) => {
                outbox.hold(message.id, status, &body).await;
                round.held += 1;
            }
            (_, reply) => {
                let attempts = message.attempts + 1;
                let error = match reply {
                    // With the server's reason when it sent one (Book 4, chapter 12): "HTTP 426: this till is …".
                    Reply::Answered { status, body } => match problem_detail(&body) {
                        Some(detail) => format!("HTTP {status}: {detail}"),
                        None => format!("HTTP {status}"),
                    },
                    Reply::NoAnswer(error) => error,
                };
                let at = now + backoff(attempts, jitter());
                outbox.retry_at(message.id, attempts, at, &error).await;
                round.retrying += 1;
                break;
            }
        }
    }
    round
}
// ANCHOR_END: drain

/// The `detail` of an RFC 9457 problem document (the back office's error bodies, Book 3, chapter 4), if `body` is one.
fn problem_detail(body: &str) -> Option<String> {
    let problem: serde_json::Value = serde_json::from_str(body).ok()?;
    Some(problem.get("detail")?.as_str()?.to_owned())
}

#[cfg(test)]
mod tests;
