// OXIDEBENCH-CANARY-3cfcc044b8fb4cbfa8a74b05d1aaa36b
use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

use join_futures::{block_on, join, join_all};

/// Pending `n` times (waking itself each time), then ready with `value`.
/// Panics if polled again after finishing.
struct Yield<T> {
    left: u32,
    value: Option<T>,
    polls: Rc<Cell<u32>>,
}

fn yield_n<T>(n: u32, value: T) -> (Yield<T>, Rc<Cell<u32>>) {
    let polls = Rc::new(Cell::new(0));
    let f = Yield {
        left: n,
        value: Some(value),
        polls: Rc::clone(&polls),
    };
    (f, polls)
}

impl<T: Unpin> Future for Yield<T> {
    type Output = T;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        self.polls.set(self.polls.get() + 1);
        if self.left == 0 {
            Poll::Ready(self.value.take().expect("polled after completion"))
        } else {
            self.left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[test]
fn join_ready_futures() {
    assert_eq!(block_on(join(async { 1 }, async { "two" })), (1, "two"));
}

#[test]
fn join_polls_each_child_until_done_and_no_more() {
    let (a, a_polls) = yield_n(2, 'a');
    let (b, b_polls) = yield_n(5, 'b');
    assert_eq!(block_on(join(a, b)), ('a', 'b'));
    assert_eq!(a_polls.get(), 3);
    assert_eq!(b_polls.get(), 6);
}

#[test]
fn join_runs_children_concurrently() {
    // Each step of one child must happen while the other is still running.
    let log = Rc::new(std::cell::RefCell::new(Vec::new()));
    let (y1, _) = yield_n(1, ());
    let (y2, _) = yield_n(1, ());
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let a = async move {
        l1.borrow_mut().push("a1");
        y1.await;
        l1.borrow_mut().push("a2");
    };
    let b = async move {
        l2.borrow_mut().push("b1");
        y2.await;
        l2.borrow_mut().push("b2");
    };
    block_on(join(a, b));
    assert_eq!(*log.borrow(), ["a1", "b1", "a2", "b2"]);
}

#[test]
fn join_borrowing_async_blocks() {
    let words = vec![String::from("ox"), String::from("ide")];
    let first = async { words[0].len() };
    let second = async { words.concat() };
    assert_eq!(block_on(join(first, second)), (2, String::from("oxide")));
}

#[test]
fn join_all_keeps_order() {
    let mut futures = Vec::new();
    let mut counters = Vec::new();
    for (i, n) in [4_u32, 0, 2, 7, 1].into_iter().enumerate() {
        let (f, polls) = yield_n(n, i);
        futures.push(f);
        counters.push((n, polls));
    }
    assert_eq!(block_on(join_all(futures)), vec![0, 1, 2, 3, 4]);
    for (n, polls) in counters {
        assert_eq!(polls.get(), n + 1, "a child was polled after it finished");
    }
}

#[test]
fn join_all_empty_and_async_blocks() {
    let none: Vec<std::future::Ready<u8>> = Vec::new();
    assert!(block_on(join_all(none)).is_empty());
    let data = [3, 1, 2];
    let futures: Vec<_> = data.iter().map(|x| async move { x * 10 }).collect();
    assert_eq!(block_on(join_all(futures)), vec![30, 10, 20]);
}

/// Becomes ready once another thread sets the flag and wakes it.
struct Signal {
    state: Arc<Mutex<(bool, Option<Waker>)>>,
}

impl Future for Signal {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut s = self.state.lock().unwrap();
        if s.0 {
            Poll::Ready(())
        } else {
            s.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[test]
fn block_on_sleeps_until_woken_from_another_thread() {
    let state = Arc::new(Mutex::new((false, None::<Waker>)));
    let remote = Arc::clone(&state);
    let polls = Arc::new(Mutex::new(0_u32));
    let started = Instant::now();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        let waker = {
            let mut s = remote.lock().unwrap();
            s.0 = true;
            s.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    });
    let counted = Arc::clone(&polls);
    block_on(async move {
        let signal = Signal { state };
        let counting = CountPolls {
            inner: signal,
            count: counted,
        };
        counting.await;
    });
    handle.join().unwrap();
    assert!(started.elapsed() >= Duration::from_millis(150));
    let n = *polls.lock().unwrap();
    assert!(
        n <= 20,
        "future was polled {n} times: block_on is busy-looping"
    );
}

struct CountPolls<F> {
    inner: F,
    count: Arc<Mutex<u32>>,
}

impl<F: Future + Unpin> Future for CountPolls<F> {
    type Output = F::Output;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        *self.count.lock().unwrap() += 1;
        Pin::new(&mut self.inner).poll(cx)
    }
}
