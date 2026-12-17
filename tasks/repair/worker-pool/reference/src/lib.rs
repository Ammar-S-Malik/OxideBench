//! A fixed-size thread pool and helpers built on it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct Pool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
    done: Arc<AtomicUsize>,
}

impl Pool {
    /// # Panics
    /// If `size` is 0.
    #[must_use]
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "pool needs at least one thread");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let done = Arc::new(AtomicUsize::new(0));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                let done = Arc::clone(&done);
                thread::spawn(move || {
                    loop {
                        let job = {
                            let guard = receiver
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                            guard.recv()
                        };
                        let Ok(job) = job else { break };
                        job();
                        done.fetch_add(1, Ordering::SeqCst);
                    }
                })
            })
            .collect();
        Self {
            workers,
            sender: Some(sender),
            done,
        }
    }

    /// Queues a job to run on one of the pool's threads.
    pub fn execute<F: FnOnce() + Send + 'static>(&self, f: F) {
        if let Some(sender) = &self.sender {
            sender.send(Box::new(f)).expect("workers are alive");
        }
    }

    /// How many jobs have finished so far.
    #[must_use]
    pub fn completed(&self) -> usize {
        self.done.load(Ordering::SeqCst)
    }

    /// Waits for every queued job to finish and stops the threads.
    pub fn join(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        drop(self.sender.take());
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Sums `data` using `threads` scoped threads, each summing one chunk.
///
/// # Panics
/// If `threads` is 0.
#[must_use]
pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
    assert!(threads > 0, "need at least one thread");
    let chunk = data.len().div_ceil(threads).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().sum::<u64>()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("summing thread panicked"))
            .sum()
    })
}

/// Counts words (split on whitespace, lower-cased) across all texts, one job
/// per text on the pool, and waits for all of them.
#[must_use]
pub fn word_counts(texts: Vec<String>, pool: &Pool) -> HashMap<String, usize> {
    let totals = Arc::new(Mutex::new(HashMap::new()));
    let (tx, rx) = mpsc::channel();
    let jobs = texts.len();
    for text in texts {
        let totals = Arc::clone(&totals);
        let tx = tx.clone();
        pool.execute(move || {
            let mut local: HashMap<String, usize> = HashMap::new();
            for w in text.split_whitespace() {
                *local.entry(w.to_lowercase()).or_default() += 1;
            }
            let mut t = totals
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            for (w, n) in local {
                *t.entry(w).or_default() += n;
            }
            drop(t);
            let _ = tx.send(());
        });
    }
    for _ in 0..jobs {
        rx.recv().expect("a word-count job died");
    }
    let mut t = totals
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::take(&mut *t)
}
