// OXIDEBENCH-CANARY-dc53fe89e945b4a3c2835715afffd1fe
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use broadcast_channel::{RecvError, SendError, TryRecvError, channel};

#[derive(Default)]
struct CountingWaker(AtomicUsize);

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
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
        thread::park_timeout(Duration::from_secs(5));
    }
}

#[test]
fn every_receiver_sees_every_message() {
    let (tx, mut a) = channel(8);
    let mut b = tx.subscribe();
    assert_eq!(tx.send(1), Ok(2));
    assert_eq!(tx.send(2), Ok(2));
    assert_eq!(a.try_recv(), Ok(1));
    assert_eq!(a.try_recv(), Ok(2));
    assert_eq!(a.try_recv(), Err(TryRecvError::Empty));
    assert_eq!(b.len(), 2);
    assert!(!b.is_empty());
    assert_eq!(b.try_recv(), Ok(1));
    assert_eq!(b.try_recv(), Ok(2));
    assert!(b.is_empty());
}

#[test]
fn subscribe_starts_at_the_present() {
    let (tx, mut a) = channel(4);
    tx.send("old").unwrap();
    let mut late = tx.subscribe();
    tx.send("new").unwrap();
    assert_eq!(late.try_recv(), Ok("new"));
    assert_eq!(a.try_recv(), Ok("old"));
    let mut clone = a.clone();
    assert_eq!(a.try_recv(), Ok("new"));
    assert_eq!(clone.try_recv(), Ok("new"), "clone starts where a was");
}

#[test]
fn slow_receivers_lag_and_resume_at_the_oldest() {
    let (tx, mut rx) = channel(3);
    for i in 0..7 {
        tx.send(i).unwrap();
    }
    assert_eq!(rx.len(), 3);
    assert_eq!(rx.try_recv(), Err(TryRecvError::Lagged(4)));
    assert_eq!(rx.try_recv(), Ok(4));
    tx.send(7).unwrap();
    tx.send(8).unwrap();
    tx.send(9).unwrap();
    assert_eq!(
        block_on(rx.recv()),
        Err(RecvError::Lagged(2)),
        "5 and 6 were dropped"
    );
    assert_eq!(block_on(rx.recv()), Ok(7));
    assert_eq!(block_on(rx.recv()), Ok(8));
    assert_eq!(block_on(rx.recv()), Ok(9));
}

#[test]
fn send_without_receivers_fails() {
    let (tx, rx) = channel::<String>(2);
    let extra = rx.clone();
    assert_eq!(tx.receiver_count(), 2);
    drop(rx);
    drop(extra);
    assert_eq!(tx.receiver_count(), 0);
    assert_eq!(tx.send("x".into()), Err(SendError("x".to_string())));
    let mut again = tx.subscribe();
    assert_eq!(tx.send("y".into()), Ok(1));
    assert_eq!(again.try_recv().as_deref(), Ok("y"));
}

#[test]
fn closed_only_after_draining() {
    let (tx, mut rx) = channel(4);
    let tx2 = tx.clone();
    tx.send(1).unwrap();
    drop(tx);
    tx2.send(2).unwrap();
    drop(tx2);
    assert_eq!(rx.try_recv(), Ok(1));
    assert_eq!(block_on(rx.recv()), Ok(2));
    assert_eq!(rx.try_recv(), Err(TryRecvError::Closed));
    assert_eq!(block_on(rx.recv()), Err(RecvError::Closed));
}

#[test]
fn pending_recv_is_woken_by_send_and_by_close() {
    let (tx, mut rx) = channel(2);
    let counter = Arc::new(CountingWaker::default());
    let waker = Waker::from(Arc::clone(&counter));
    let mut cx = Context::from_waker(&waker);
    {
        let mut fut = pin!(rx.recv());
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        assert!(fut.as_mut().poll(&mut cx).is_pending());
        tx.send(5).unwrap();
        assert!(counter.0.load(Ordering::SeqCst) >= 1);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(Ok(5)));
    }
    let before = counter.0.load(Ordering::SeqCst);
    let mut fut = pin!(rx.recv());
    assert!(fut.as_mut().poll(&mut cx).is_pending());
    drop(tx);
    assert!(counter.0.load(Ordering::SeqCst) > before, "close wakes");
    assert_eq!(
        fut.as_mut().poll(&mut cx),
        Poll::Ready(Err(RecvError::Closed))
    );
}

#[test]
fn works_across_threads() {
    let (tx, rx) = channel(64);
    let handles: Vec<_> = (0..3)
        .map(|_| {
            let mut rx = rx.clone();
            thread::spawn(move || {
                let mut got = Vec::new();
                loop {
                    match block_on(rx.recv()) {
                        Ok(v) => got.push(v),
                        Err(RecvError::Closed) => return got,
                        Err(RecvError::Lagged(n)) => panic!("lagged {n}"),
                    }
                }
            })
        })
        .collect();
    drop(rx);
    let producers: Vec<_> = (0..2)
        .map(|p| {
            let tx = tx.clone();
            thread::spawn(move || {
                for i in 0..20 {
                    tx.send(p * 100 + i).unwrap();
                    thread::sleep(Duration::from_micros(200));
                }
            })
        })
        .collect();
    drop(tx);
    for p in producers {
        p.join().unwrap();
    }
    for h in handles {
        let mut got = h.join().unwrap();
        assert_eq!(got.len(), 40);
        let firsts: Vec<i32> = got.iter().copied().filter(|v| *v < 100).collect();
        assert_eq!(
            firsts,
            (0..20).collect::<Vec<_>>(),
            "per-producer order kept"
        );
        got.sort_unstable();
        got.dedup();
        assert_eq!(got.len(), 40);
    }
}

#[test]
#[should_panic(expected = "capacity")]
fn zero_capacity_panics() {
    let _ = channel::<u8>(0);
}

#[test]
fn handles_are_send_and_sync_where_expected() {
    fn send<T: Send>() {}
    fn sync<T: Sync>() {}
    send::<broadcast_channel::Sender<String>>();
    sync::<broadcast_channel::Sender<String>>();
    send::<broadcast_channel::Receiver<String>>();
}
