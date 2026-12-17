// OXIDEBENCH-CANARY-0fdab81a05c3f9094aadf0194c18fd56
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use watch_channel::{Closed, Receiver, Sender, channel};

#[derive(Default)]
struct CountingWaker(AtomicUsize);

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn counting() -> (Arc<CountingWaker>, Waker) {
    let c = Arc::new(CountingWaker::default());
    let w = Waker::from(Arc::clone(&c));
    (c, w)
}

struct ThreadWaker(thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park_timeout(Duration::from_millis(50));
    }
}

#[test]
fn initial_value_is_seen() {
    let (_tx, mut rx) = channel(7);
    assert_eq!(rx.get(), 7);
    assert_eq!(rx.has_changed(), Ok(false));
    assert_eq!(rx.get_and_mark(), 7);
}

#[test]
fn send_marks_changed_until_marked() {
    let (tx, mut rx) = channel(String::from("a"));
    tx.send("b".to_string());
    assert_eq!(rx.has_changed(), Ok(true));
    assert_eq!(rx.get(), "b");
    assert_eq!(
        rx.has_changed(),
        Ok(true),
        "get does not mark the value seen"
    );
    assert_eq!(rx.get_and_mark(), "b");
    assert_eq!(rx.has_changed(), Ok(false));
}

#[test]
fn only_latest_value_is_kept() {
    let (tx, mut rx) = channel(0);
    for i in 1..=5 {
        tx.send(i);
    }
    assert_eq!(block_on(rx.changed()), Ok(()));
    assert_eq!(rx.get(), 5);
    assert_eq!(
        rx.has_changed(),
        Ok(false),
        "one changed() covers all sends"
    );
}

#[test]
fn changed_waits_and_is_woken() {
    let (tx, mut rx) = channel(1);
    let (count, waker) = counting();
    let mut cx = Context::from_waker(&waker);
    {
        let mut fut = pin!(rx.changed());
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        tx.send(2);
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(())));
    }
    assert_eq!(rx.get(), 2);
    assert_eq!(rx.has_changed(), Ok(false));
}

#[test]
fn only_newest_waker_of_a_receiver_is_woken() {
    let (tx, mut rx) = channel(1);
    let (c1, w1) = counting();
    let (c2, w2) = counting();
    let mut fut = pin!(rx.changed());
    assert!(
        fut.as_mut()
            .poll(&mut Context::from_waker(&w1))
            .is_pending()
    );
    assert!(
        fut.as_mut()
            .poll(&mut Context::from_waker(&w2))
            .is_pending()
    );
    tx.send(2);
    assert_eq!(c1.0.load(Ordering::SeqCst), 0);
    assert_eq!(c2.0.load(Ordering::SeqCst), 1);
}

#[test]
fn every_waiting_receiver_is_woken() {
    let (tx, mut rx1) = channel(0);
    let mut rx2 = rx1.clone();
    let mut rx3 = tx.subscribe();
    let (c1, w1) = counting();
    let (c2, w2) = counting();
    let (c3, w3) = counting();
    let mut f1 = pin!(rx1.changed());
    let mut f2 = pin!(rx2.changed());
    let mut f3 = pin!(rx3.changed());
    assert!(f1.as_mut().poll(&mut Context::from_waker(&w1)).is_pending());
    assert!(f2.as_mut().poll(&mut Context::from_waker(&w2)).is_pending());
    assert!(f3.as_mut().poll(&mut Context::from_waker(&w3)).is_pending());
    tx.send(1);
    for c in [&c1, &c2, &c3] {
        assert_eq!(c.0.load(Ordering::SeqCst), 1);
    }
    assert!(f1.as_mut().poll(&mut Context::from_waker(&w1)).is_ready());
    assert!(f2.as_mut().poll(&mut Context::from_waker(&w2)).is_ready());
    assert!(f3.as_mut().poll(&mut Context::from_waker(&w3)).is_ready());
}

#[test]
fn clone_keeps_seen_version_subscribe_starts_current() {
    let (tx, mut rx) = channel(0);
    tx.send(1);
    let clone = rx.clone();
    assert_eq!(clone.has_changed(), Ok(true));
    let _ = rx.get_and_mark();
    let clone2 = rx.clone();
    assert_eq!(clone2.has_changed(), Ok(false));
    let sub = tx.subscribe();
    assert_eq!(sub.has_changed(), Ok(false));
    tx.send(2);
    assert_eq!(sub.has_changed(), Ok(true));
}

#[test]
fn receiver_count_tracks_clones_and_drops() {
    let (tx, rx) = channel(());
    assert_eq!(tx.receiver_count(), 1);
    let a = rx.clone();
    let b = tx.subscribe();
    assert_eq!(tx.receiver_count(), 3);
    drop(a);
    drop(rx);
    assert_eq!(tx.receiver_count(), 1);
    drop(b);
    assert_eq!(tx.receiver_count(), 0);
    tx.send(());
}

#[test]
fn send_if_modified_only_notifies_on_true() {
    let (tx, rx) = channel(vec![1]);
    assert!(!tx.send_if_modified(|_| false));
    assert_eq!(rx.has_changed(), Ok(false));
    assert!(tx.send_if_modified(|v| {
        v.push(2);
        true
    }));
    assert_eq!(rx.has_changed(), Ok(true));
    assert_eq!(rx.get(), vec![1, 2]);
    let changed_silently = tx.send_if_modified(|v| {
        v.push(3);
        false
    });
    assert!(!changed_silently);
    assert_eq!(rx.get(), vec![1, 2, 3], "the edit is kept even when false");
}

#[test]
fn dropping_sender_closes_after_unseen_value() {
    let (tx, mut rx) = channel(1);
    tx.send(2);
    drop(tx);
    assert_eq!(rx.has_changed(), Ok(true));
    assert_eq!(block_on(rx.changed()), Ok(()));
    assert_eq!(rx.get(), 2);
    assert_eq!(rx.has_changed(), Err(Closed));
    assert_eq!(block_on(rx.changed()), Err(Closed));
}

#[test]
fn dropping_sender_wakes_waiters() {
    let (tx, mut rx) = channel(1);
    let (count, waker) = counting();
    let mut fut = pin!(rx.changed());
    assert!(
        fut.as_mut()
            .poll(&mut Context::from_waker(&waker))
            .is_pending()
    );
    drop(tx);
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    assert_eq!(
        fut.as_mut().poll(&mut Context::from_waker(&waker)),
        Poll::Ready(Err(Closed))
    );
}

#[test]
fn works_across_threads() {
    let (tx, rx) = channel(0u64);
    let mut handles = Vec::new();
    for _ in 0..4 {
        let mut rx = rx.clone();
        handles.push(thread::spawn(move || {
            let mut last = 0;
            while block_on(rx.changed()).is_ok() {
                let v = rx.get_and_mark();
                assert!(v >= last, "values only grow");
                last = v;
            }
            last
        }));
    }
    drop(rx);
    for i in 1..=200 {
        tx.send(i);
        if i % 50 == 0 {
            thread::sleep(Duration::from_millis(5));
        }
    }
    drop(tx);
    for h in handles {
        assert_eq!(h.join().unwrap(), 200);
    }
}

#[test]
fn types_are_send_and_sync() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Sender<String>>();
    send_sync::<Receiver<String>>();
}
