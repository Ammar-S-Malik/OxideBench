// OXIDEBENCH-CANARY-28a6bf4759fe6fe5bd42f07c7ec68ee7
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use notify::{Notified, Notify};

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

fn poll(f: &mut Pin<Box<Notified<'_>>>, waker: &Waker) -> Poll<()> {
    f.as_mut().poll(&mut Context::from_waker(waker))
}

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

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn types_are_thread_safe() {
    assert_send_sync::<Notify>();
    fn send<T: Send>(_: &T) {}
    let n = Notify::new();
    send(&n.notified());
}

#[test]
fn notify_one_wakes_the_oldest_waiter() {
    let n = Notify::new();
    let (c1, w1) = counting();
    let (c2, w2) = counting();
    let mut a = Box::pin(n.notified());
    let mut b = Box::pin(n.notified());
    assert_eq!(poll(&mut b, &w2), Poll::Pending);
    assert_eq!(poll(&mut a, &w1), Poll::Pending);
    assert_eq!(n.waiting(), 2);
    n.notify_one();
    assert_eq!(
        c1.0.load(Ordering::SeqCst),
        1,
        "the first created waiter is woken"
    );
    assert_eq!(c2.0.load(Ordering::SeqCst), 0);
    assert_eq!(n.waiting(), 1);
    assert_eq!(poll(&mut b, &w2), Poll::Pending);
    assert_eq!(poll(&mut a, &w1), Poll::Ready(()));
    n.notify_one();
    assert_eq!(c2.0.load(Ordering::SeqCst), 1);
    assert_eq!(poll(&mut b, &w2), Poll::Ready(()));
    assert_eq!(n.waiting(), 0);
}

#[test]
fn registration_happens_at_creation() {
    let n = Notify::new();
    let (_c, w) = counting();
    let mut early = Box::pin(n.notified());
    let mut late = Box::pin(n.notified());
    assert_eq!(poll(&mut late, &w), Poll::Pending);
    n.notify_one();
    assert_eq!(
        poll(&mut late, &w),
        Poll::Pending,
        "the unpolled earlier waiter was picked"
    );
    assert_eq!(poll(&mut early, &w), Poll::Ready(()));
}

#[test]
fn permits_are_stored_but_do_not_stack() {
    let n = Notify::new();
    let (_c, w) = counting();
    n.notify_one();
    n.notify_one();
    n.notify_one();
    let mut a = Box::pin(n.notified());
    assert_eq!(poll(&mut a, &w), Poll::Ready(()));
    let mut b = Box::pin(n.notified());
    assert_eq!(poll(&mut b, &w), Poll::Pending, "only one permit is kept");
    n.notify_one();
    assert_eq!(poll(&mut b, &w), Poll::Ready(()));
    assert_eq!(
        poll(&mut b, &w),
        Poll::Ready(()),
        "polling again after Ready stays Ready"
    );
}

#[test]
fn notify_waiters_wakes_everyone_present_only() {
    let n = Notify::new();
    let (c, w) = counting();
    let mut a = Box::pin(n.notified());
    let mut b = Box::pin(n.notified());
    assert_eq!(poll(&mut a, &w), Poll::Pending);
    assert_eq!(poll(&mut b, &w), Poll::Pending);
    n.notify_waiters();
    assert_eq!(c.0.load(Ordering::SeqCst), 2);
    let mut later = Box::pin(n.notified());
    assert_eq!(poll(&mut later, &w), Poll::Pending, "no permit is stored");
    assert_eq!(poll(&mut a, &w), Poll::Ready(()));
    assert_eq!(poll(&mut b, &w), Poll::Ready(()));
    let mut unpolled = Box::pin(n.notified());
    n.notify_waiters();
    assert_eq!(
        poll(&mut unpolled, &w),
        Poll::Ready(()),
        "unpolled waiters count"
    );
    assert_eq!(poll(&mut later, &w), Poll::Ready(()));
}

#[test]
fn dropped_notifications_pass_on() {
    let n = Notify::new();
    let (c2, w2) = counting();
    let a = Box::pin(n.notified());
    let mut b = Box::pin(n.notified());
    assert_eq!(poll(&mut b, &w2), Poll::Pending);
    n.notify_one();
    drop(a);
    assert_eq!(c2.0.load(Ordering::SeqCst), 1, "the next waiter gets it");
    assert_eq!(poll(&mut b, &w2), Poll::Ready(()));

    let lone = Box::pin(n.notified());
    n.notify_one();
    drop(lone);
    let (_c, w) = counting();
    let mut next = Box::pin(n.notified());
    assert_eq!(
        poll(&mut next, &w),
        Poll::Ready(()),
        "with nobody waiting it becomes the permit"
    );

    let all = Box::pin(n.notified());
    n.notify_waiters();
    drop(all);
    let mut after = Box::pin(n.notified());
    assert_eq!(
        poll(&mut after, &w),
        Poll::Pending,
        "notify_waiters is not passed on"
    );

    let waiting = Box::pin(n.notified());
    drop(waiting);
    assert_eq!(n.waiting(), 1);
}

#[test]
fn works_across_threads() {
    let n = Arc::new(Notify::new());
    let ready = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let n = Arc::clone(&n);
            let ready = Arc::clone(&ready);
            thread::spawn(move || {
                let fut = n.notified();
                ready.fetch_add(1, Ordering::SeqCst);
                block_on(fut);
            })
        })
        .collect();
    while ready.load(Ordering::SeqCst) < 4 {
        thread::sleep(Duration::from_millis(1));
    }
    n.notify_one();
    n.notify_one();
    n.notify_waiters();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(n.waiting(), 0);
}
