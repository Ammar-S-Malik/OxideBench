// OXIDEBENCH-CANARY-23eb9533e09addfb9b522a4689628347
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use fair_semaphore::{Acquire, Permit, Semaphore};

#[derive(Default)]
struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct Task {
    count: Arc<Count>,
    waker: Waker,
}

impl Task {
    fn new() -> Self {
        let count = Arc::new(Count::default());
        let waker = Waker::from(Arc::clone(&count));
        Task { count, waker }
    }

    fn wakes(&self) -> usize {
        self.count.0.load(Ordering::SeqCst)
    }

    fn poll<'a>(&self, f: &mut Acquire<'a>) -> Option<Permit<'a>> {
        match Pin::new(f).poll(&mut Context::from_waker(&self.waker)) {
            Poll::Ready(p) => Some(p),
            Poll::Pending => None,
        }
    }
}

#[test]
fn immediate_permits() {
    let sem = Semaphore::new(2);
    let t = Task::new();
    let mut a = sem.acquire();
    let p1 = t.poll(&mut a).expect("free permit");
    let p2 = sem.try_acquire().expect("free permit");
    assert_eq!(sem.available(), 0);
    assert!(sem.try_acquire().is_none());
    drop(p1);
    assert_eq!(sem.available(), 1);
    drop(p2);
    assert_eq!(sem.available(), 2);
}

#[test]
fn waiters_served_in_order() {
    let sem = Semaphore::new(1);
    let held = sem.try_acquire().unwrap();
    let (ta, tb) = (Task::new(), Task::new());
    let mut a = sem.acquire();
    let mut b = sem.acquire();
    assert!(tb.poll(&mut b).is_none());
    assert!(ta.poll(&mut a).is_none());
    drop(held);
    assert_eq!(tb.wakes(), 1);
    assert_eq!(ta.wakes(), 0);
    assert!(ta.poll(&mut a).is_none());
    let pb = tb.poll(&mut b).expect("b waited first");
    drop(pb);
    assert_eq!(ta.wakes(), 1);
    assert!(ta.poll(&mut a).is_some());
}

#[test]
fn no_barging() {
    let sem = Semaphore::new(1);
    let held = sem.try_acquire().unwrap();
    let t = Task::new();
    let mut waiting = sem.acquire();
    assert!(t.poll(&mut waiting).is_none());
    drop(held);
    assert_eq!(sem.available(), 1);
    assert!(sem.try_acquire().is_none());
    let late = Task::new();
    let mut newcomer = sem.acquire();
    assert!(late.poll(&mut newcomer).is_none());
    let p = t.poll(&mut waiting).expect("front waiter gets it");
    assert_eq!(late.wakes(), 0);
    drop(p);
    assert_eq!(late.wakes(), 1);
    assert!(late.poll(&mut newcomer).is_some());
}

#[test]
fn latest_waker_is_used() {
    let sem = Semaphore::new(1);
    let held = sem.try_acquire().unwrap();
    let (t1, t2) = (Task::new(), Task::new());
    let mut a = sem.acquire();
    assert!(t1.poll(&mut a).is_none());
    assert!(t2.poll(&mut a).is_none());
    drop(held);
    assert_eq!(t1.wakes(), 0);
    assert_eq!(t2.wakes(), 1);
}

#[test]
fn chain_wakes_when_several_free() {
    let sem = Semaphore::new(2);
    let p1 = sem.try_acquire().unwrap();
    let p2 = sem.try_acquire().unwrap();
    let (ta, tb, tc) = (Task::new(), Task::new(), Task::new());
    let (mut a, mut b, mut c) = (sem.acquire(), sem.acquire(), sem.acquire());
    assert!(ta.poll(&mut a).is_none());
    assert!(tb.poll(&mut b).is_none());
    assert!(tc.poll(&mut c).is_none());
    drop(p1);
    drop(p2);
    assert_eq!(ta.wakes(), 2);
    assert_eq!(tb.wakes(), 0);
    let _pa = ta.poll(&mut a).unwrap();
    assert_eq!(tb.wakes(), 1);
    let _pb = tb.poll(&mut b).unwrap();
    assert_eq!(tc.wakes(), 0);
    assert!(tc.poll(&mut c).is_none());
}

#[test]
fn cancelling_the_front_waiter_passes_the_permit_on() {
    let sem = Semaphore::new(1);
    let held = sem.try_acquire().unwrap();
    let (ta, tb) = (Task::new(), Task::new());
    let mut a = sem.acquire();
    let mut b = sem.acquire();
    assert!(ta.poll(&mut a).is_none());
    assert!(tb.poll(&mut b).is_none());
    drop(held);
    assert_eq!(ta.wakes(), 1);
    drop(a);
    assert_eq!(tb.wakes(), 1);
    assert!(tb.poll(&mut b).is_some());
}

#[test]
fn cancelling_a_middle_waiter() {
    let sem = Semaphore::new(1);
    let held = sem.try_acquire().unwrap();
    let (ta, tb, tc) = (Task::new(), Task::new(), Task::new());
    let (mut a, mut b, mut c) = (sem.acquire(), sem.acquire(), sem.acquire());
    assert!(ta.poll(&mut a).is_none());
    assert!(tb.poll(&mut b).is_none());
    assert!(tc.poll(&mut c).is_none());
    drop(b);
    assert_eq!(tc.wakes(), 0);
    drop(held);
    let pa = ta.poll(&mut a).unwrap();
    drop(pa);
    assert_eq!(tc.wakes(), 1);
    let pc = tc.poll(&mut c);
    assert!(pc.is_some());
    assert_eq!(sem.available(), 0);
}

#[test]
fn dropping_unpolled_or_finished_acquire_is_harmless() {
    let sem = Semaphore::new(1);
    drop(sem.acquire());
    let t = Task::new();
    let mut a = sem.acquire();
    let p = t.poll(&mut a).unwrap();
    drop(a);
    drop(p);
    assert_eq!(sem.available(), 1);
    assert!(sem.try_acquire().is_some());
}

#[test]
fn acquire_is_unpin() {
    fn check<T: Unpin>() {}
    check::<Acquire<'static>>();
}
