// OXIDEBENCH-CANARY-16cdfcb34838b14415e69ddde81a4e00
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use oneshot_channel::{Canceled, Receiver, Sender, channel};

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

fn poll<F: Future + Unpin>(f: &mut F, waker: &Waker) -> Poll<F::Output> {
    Pin::new(f).poll(&mut Context::from_waker(waker))
}

/// Runs a future to completion on this thread, parking between polls.
fn block_on<F: Future>(fut: F) -> F::Output {
    struct Unparker(thread::Thread);
    impl Wake for Unparker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unparker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}

#[test]
fn send_before_poll() {
    let (tx, mut rx) = channel();
    tx.send(5).unwrap();
    let (_, w) = counting();
    assert_eq!(poll(&mut rx, &w), Poll::Ready(Ok(5)));
}

#[test]
fn send_wakes_the_latest_waker() {
    let (tx, mut rx) = channel::<String>();
    let (first, w1) = counting();
    let (second, w2) = counting();
    assert_eq!(poll(&mut rx, &w1), Poll::Pending);
    assert_eq!(poll(&mut rx, &w2), Poll::Pending);
    tx.send("hi".into()).unwrap();
    assert_eq!(first.0.load(Ordering::SeqCst), 0);
    assert_eq!(second.0.load(Ordering::SeqCst), 1);
    assert_eq!(poll(&mut rx, &w2), Poll::Ready(Ok("hi".to_owned())));
}

#[test]
fn dropping_the_sender_cancels() {
    let (tx, mut rx) = channel::<u8>();
    let (count, w) = counting();
    assert_eq!(poll(&mut rx, &w), Poll::Pending);
    drop(tx);
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    assert_eq!(poll(&mut rx, &w), Poll::Ready(Err(Canceled)));
}

#[test]
fn dropping_the_receiver_closes() {
    let (tx, rx) = channel::<Vec<u8>>();
    assert!(!tx.is_closed());
    drop(rx);
    assert!(tx.is_closed());
    assert_eq!(tx.send(vec![1, 2]), Err(vec![1, 2]));
}

#[test]
fn try_recv_states() {
    let (tx, mut rx) = channel();
    assert_eq!(rx.try_recv(), Ok(None));
    tx.send('x').unwrap();
    assert_eq!(rx.try_recv(), Ok(Some('x')));
    let (tx2, mut rx2) = channel::<char>();
    drop(tx2);
    assert_eq!(rx2.try_recv(), Err(Canceled));
}

#[test]
fn works_across_threads() {
    let (tx, rx) = channel();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        tx.send(String::from("from a thread")).unwrap();
    });
    assert_eq!(block_on(rx), Ok("from a thread".to_owned()));
    handle.join().unwrap();
}

#[test]
fn many_channels_across_threads() {
    let mut receivers = Vec::new();
    let mut handles = Vec::new();
    for i in 0..8u64 {
        let (tx, rx) = channel();
        receivers.push(rx);
        handles.push(thread::spawn(move || {
            thread::sleep(Duration::from_millis(8 - i));
            if i % 3 == 0 {
                drop(tx)
            } else {
                tx.send(i * i).unwrap()
            }
        }));
    }
    let results: Vec<_> = receivers.into_iter().map(block_on).collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(
        results,
        [
            Err(Canceled),
            Ok(1),
            Ok(4),
            Err(Canceled),
            Ok(16),
            Ok(25),
            Err(Canceled),
            Ok(49)
        ]
    );
}

#[test]
fn halves_are_send_and_unpin() {
    fn check<T: Send + Unpin>() {}
    check::<Sender<String>>();
    check::<Receiver<String>>();
}
