//! The outbox's rules, with fakes for both ports: a Vec for the storage, a script for the network.
use super::*;
use proptest::prelude::*;

// ANCHOR: fakes
/// The outbox as a Vec: each message, and what happened to it.
#[derive(Default)]
struct Memory {
    messages: Vec<(Message, String)>,
}

impl Memory {
    fn with_sales(numbers: &[u64]) -> Memory {
        let message = |(i, &number): (usize, &u64)| Message {
            id: i as i64 + 1,
            kind: Kind::Sale,
            number,
            body: format!("{{\"invoice\": {number}}}"),
            attempts: 0,
            due_at: 0,
        };
        let messages = numbers.iter().enumerate().map(message);
        Memory {
            messages: messages.map(|m| (m, "waiting".into())).collect(),
        }
    }

    fn states(&self) -> Vec<&str> {
        self.messages
            .iter()
            .map(|(_, state)| state.as_str())
            .collect()
    }

    fn entry(&mut self, id: i64) -> &mut (Message, String) {
        self.messages.iter_mut().find(|(m, _)| m.id == id).unwrap()
    }
}

impl Outbox for Memory {
    async fn waiting(&mut self) -> Vec<Message> {
        let open =
            |(_, state): &&(Message, String)| state != "delivered" && !state.starts_with("held");
        self.messages
            .iter()
            .filter(open)
            .map(|(m, _)| m.clone())
            .collect()
    }
    async fn delivered(&mut self, id: i64, _status: u16) {
        self.entry(id).1 = "delivered".into();
    }
    async fn retry_at(&mut self, id: i64, attempts: u32, at: u64, error: &str) {
        let entry = self.entry(id);
        (entry.0.attempts, entry.0.due_at) = (attempts, at);
        entry.1 = format!("retry at {at}: {error}");
    }
    async fn hold(&mut self, id: i64, status: u16, _problem: &str) {
        self.entry(id).1 = format!("held: {status}");
    }
}

/// The network as a script: the replies to give, in order; what was sent, to check.
struct Script {
    replies: Vec<Reply>,
    sent: Vec<u64>,
}

impl Uplink for Script {
    async fn send(&mut self, message: &Message) -> Reply {
        self.sent.push(message.number);
        self.replies.remove(0)
    }
}

fn answered(status: u16) -> Reply {
    Reply::Answered {
        status,
        body: String::new(),
    }
}
// ANCHOR_END: fakes

// ANCHOR: tests
#[tokio::test]
async fn a_lost_network_stops_the_round_and_keeps_the_order() {
    let mut outbox = Memory::with_sales(&[1_024, 1_025, 1_026]);
    let mut net = Script {
        replies: vec![answered(201), Reply::NoAnswer("connection refused".into())],
        sent: vec![],
    };
    let round = drain(&mut outbox, &mut net, 1_000, || 0.0).await;
    assert_eq!(
        round,
        Round {
            delivered: 1,
            retrying: 1,
            held: 0
        }
    );
    assert_eq!(net.sent, [1_024, 1_025]); // 1_026 wasn't tried: it would have failed too
    assert_eq!(
        outbox.states(),
        ["delivered", "retry at 1003: connection refused", "waiting"]
    );

    // Too early: 1_025 isn't due yet, and 1_026 waits behind it, so nothing goes out of order.
    let mut net = Script {
        replies: vec![],
        sent: vec![],
    };
    let early = drain(&mut outbox, &mut net, 1_001, || 0.0).await;
    assert_eq!((early, net.sent), (Round::default(), vec![]));

    // The network is back; 1_025's first answer had been lost, so the back office says 200: already posted.
    let mut net = Script {
        replies: vec![answered(200), answered(201)],
        sent: vec![],
    };
    let round = drain(&mut outbox, &mut net, 1_003, || 0.0).await;
    assert_eq!((round.delivered, net.sent), (2, vec![1_025, 1_026]));
}

#[tokio::test]
async fn a_refused_sale_is_held_and_the_rest_go_on() {
    let mut outbox = Memory::with_sales(&[1_024, 1_025]);
    let mut net = Script {
        replies: vec![answered(422), answered(201)],
        sent: vec![],
    };
    let round = drain(&mut outbox, &mut net, 1_000, || 0.0).await;
    assert_eq!(
        round,
        Round {
            delivered: 1,
            retrying: 0,
            held: 1
        }
    );
    assert_eq!(outbox.states(), ["held: 422", "delivered"]);
}

#[test]
fn every_answer_has_a_verdict() {
    assert_eq!(verdict(&answered(201)), Verdict::Delivered);
    assert_eq!(verdict(&answered(200)), Verdict::Delivered);
    for status in [401, 403, 408, 426, 429, 500, 502, 503] {
        assert_eq!(verdict(&answered(status)), Verdict::Retry, "{status}");
    }
    for status in [400, 404, 409, 415, 422] {
        assert_eq!(verdict(&answered(status)), Verdict::Hold, "{status}");
    }
}

proptest! {
    /// Waits grow with each attempt, never pass 15 minutes, and jitter keeps at least half of the wait.
    #[test]
    fn backoff_grows_to_a_cap(attempts in 1u32..60, jitter in 0.0f64..=1.0) {
        let wait = backoff(attempts, jitter);
        let full = backoff(attempts, 1.0);
        prop_assert!(full <= 900);
        prop_assert!(wait * 2 >= full && wait <= full);
        prop_assert!(backoff(attempts + 1, 1.0) >= full);
    }
}
// ANCHOR_END: tests
