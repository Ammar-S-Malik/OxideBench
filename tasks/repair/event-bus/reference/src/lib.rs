//! A tiny publish/subscribe bus.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// A subscriber: gets each message and may reply.
pub type Handler = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Handlers by topic, plus a shared log of every published message.
#[derive(Default)]
pub struct Bus {
    handlers: HashMap<String, Vec<Handler>>,
    log: Arc<Mutex<Vec<String>>>,
}

impl Bus {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscribes `f` to `topic`.
    pub fn on<F>(&mut self, topic: &str, f: F)
    where
        F: Fn(&str) -> Option<String> + Send + Sync + 'static,
    {
        self.handlers
            .entry(topic.to_owned())
            .or_default()
            .push(Box::new(f));
    }

    /// A handle to the log that stays valid after the bus is gone.
    #[must_use]
    pub fn log_handle(&self) -> Arc<Mutex<Vec<String>>> {
        Arc::clone(&self.log)
    }

    /// Every message published so far, as `"topic: message"`.
    #[must_use]
    pub fn log(&self) -> Vec<String> {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Delivers `msg` to the topic's handlers in subscription order and
    /// returns their replies.
    #[must_use]
    pub fn publish(&self, topic: &str, msg: &str) -> Vec<String> {
        let entry = format!("{topic}: {msg}");
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(entry);
        self.handlers
            .get(topic)
            .map_or_else(Vec::new, |hs| hs.iter().filter_map(|h| h(msg)).collect())
    }

    /// Publishes each message on its own thread; replies come back in the
    /// order of `msgs`.
    #[must_use]
    pub fn publish_parallel(&self, topic: &str, msgs: &[&str]) -> Vec<Vec<String>> {
        thread::scope(|s| {
            let handles: Vec<_> = msgs
                .iter()
                .map(|msg| s.spawn(move || self.publish(topic, msg)))
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("handler panicked"))
                .collect()
        })
    }
}

/// A handler that replies with `prefix` followed by the message.
pub fn prefixer(prefix: &str) -> impl Fn(&str) -> Option<String> + Send + Sync + 'static {
    let prefix = prefix.to_owned();
    move |msg| Some(format!("{prefix}{msg}"))
}

/// The first reply containing `needle`, borrowed from `replies`.
#[must_use]
pub fn first_reply<'a>(replies: &'a [String], needle: &str) -> Option<&'a str> {
    replies
        .iter()
        .map(String::as_str)
        .find(|r| r.contains(needle))
}

/// Joins the log into one line per entry, numbered from 1.
#[must_use]
pub fn numbered_log(bus: &Bus) -> String {
    let mut out = String::new();
    for (i, entry) in bus.log().iter().enumerate() {
        let line = format!("{}. {entry}\n", i + 1);
        out.push_str(&line);
    }
    out
}
