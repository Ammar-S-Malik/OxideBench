// OXIDEBENCH-CANARY-22d508c799f46d38cf27d08ec9f04e56
use mini_executor::{Executor, yield_now};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// A one-shot value sent from another thread, waking whoever waits.
#[derive(Default)]
struct Slot {
    value: Option<u32>,
    waker: Option<Waker>,
}

#[derive(Clone, Default)]
struct Remote(Arc<Mutex<Slot>>);

impl Remote {
    fn send_later(&self, v: u32, ms: u64) {
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let w = {
                let mut s = me.0.lock().unwrap();
                s.value = Some(v);
                s.waker.take()
            };
            if let Some(w) = w {
                w.wake();
            }
        });
    }
}

impl Future for Remote {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let mut s = self.0.lock().unwrap();
        match s.value.take() {
            Some(v) => Poll::Ready(v),
            None => {
                s.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Wakes its task `n` times in a row before finishing, counting polls.
struct MultiWake {
    polls: Rc<Cell<u32>>,
}

impl Future for MultiWake {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        self.polls.set(self.polls.get() + 1);
        if self.polls.get() == 1 {
            cx.waker().wake_by_ref();
            cx.waker().wake_by_ref();
            cx.waker().clone().wake();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }
}

#[test]
fn spawn_and_join() {
    let ex = Executor::new();
    let a = ex.spawn(async { 1 + 1 });
    let b = ex.spawn(async { String::from("b") });
    assert_eq!(ex.active(), 2);
    let (x, y) = ex.block_on(async { (a.await, b.await) });
    assert_eq!(x, Some(2));
    assert_eq!(y.as_deref(), Some("b"));
    assert_eq!(ex.active(), 0);
}

#[test]
fn tasks_run_in_wake_order_and_interleave() {
    let ex = Executor::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    for name in ["a", "b", "c"] {
        let log = Rc::clone(&log);
        ex.spawn(async move {
            for i in 0..2 {
                log.borrow_mut().push(format!("{name}{i}"));
                yield_now().await;
            }
        });
    }
    let polls = ex.run_until_stalled();
    assert_eq!(*log.borrow(), ["a0", "b0", "c0", "a1", "b1", "c1"]);
    assert_eq!(polls, 9);
    assert_eq!(ex.run_until_stalled(), 0);
}

#[test]
fn repeated_wakes_poll_once() {
    let ex = Executor::new();
    let polls = Rc::new(Cell::new(0));
    let h = ex.spawn(MultiWake {
        polls: Rc::clone(&polls),
    });
    assert_eq!(ex.run_until_stalled(), 2);
    assert_eq!(polls.get(), 2);
    assert!(h.is_finished());
}

#[test]
fn tasks_spawn_tasks() {
    let ex = Executor::new();
    let inner_ex = ex.clone();
    let total = ex.block_on(async move {
        let handles: Vec<_> = (1..=4u32)
            .map(|i| {
                let ex2 = inner_ex.clone();
                inner_ex.spawn(async move {
                    let sq = ex2.spawn(async move { i * i });
                    yield_now().await;
                    sq.await.unwrap()
                })
            })
            .collect();
        let mut sum = 0;
        for h in handles {
            sum += h.await.unwrap();
        }
        sum
    });
    assert_eq!(total, 30);
}

#[test]
fn wakes_from_other_threads() {
    let ex = Executor::new();
    let r1 = Remote::default();
    let r2 = Remote::default();
    r1.send_later(7, 30);
    r2.send_later(5, 60);
    let t = ex.spawn(r2.clone());
    let start = Instant::now();
    let v = ex.block_on(async { r1.await + t.await.unwrap() });
    assert_eq!(v, 12);
    assert!(start.elapsed() >= Duration::from_millis(55));
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn block_on_sleeps_instead_of_spinning() {
    let ex = Executor::new();
    let polls = Rc::new(Cell::new(0));
    let r = Remote::default();
    r.send_later(1, 100);
    let p = Rc::clone(&polls);
    let mut inner = r.clone();
    let v = ex.block_on(std::future::poll_fn(move |cx| {
        p.set(p.get() + 1);
        Pin::new(&mut inner).poll(cx)
    }));
    assert_eq!(v, 1);
    assert!(polls.get() <= 3, "polled {} times", polls.get());
}

#[test]
fn abort_drops_the_future() {
    let ex = Executor::new();
    let token = Rc::new(());
    let t2 = Rc::clone(&token);
    let started = Rc::new(Cell::new(false));
    let s2 = Rc::clone(&started);
    let h = ex.spawn(async move {
        let _keep = t2;
        s2.set(true);
        std::future::pending::<()>().await;
    });
    ex.run_until_stalled();
    assert!(started.get());
    assert_eq!(Rc::strong_count(&token), 2);
    h.abort();
    assert_eq!(Rc::strong_count(&token), 1);
    assert!(h.is_finished());
    assert_eq!(ex.active(), 0);
    assert_eq!(ex.block_on(h), None);
}

#[test]
fn abort_before_first_poll_and_after_finish() {
    let ex = Executor::new();
    let ran = Rc::new(Cell::new(false));
    let r2 = Rc::clone(&ran);
    let h = ex.spawn(async move { r2.set(true) });
    h.abort();
    ex.run_until_stalled();
    assert!(!ran.get());
    let done = ex.spawn(async { 3 });
    ex.run_until_stalled();
    done.abort();
    assert_eq!(ex.block_on(done), Some(3));
}

#[test]
fn a_task_can_abort_itself() {
    let ex = Executor::new();
    let (tx, rx) = mpsc::channel::<mini_executor::JoinHandle<()>>();
    let token = Rc::new(());
    let t2 = Rc::clone(&token);
    let h = ex.spawn(async move {
        let _keep = t2;
        let me = rx.recv().unwrap();
        me.abort();
        yield_now().await;
        unreachable!("aborted tasks are not polled again");
    });
    let watcher_saw = Rc::new(Cell::new(None));
    let w2 = Rc::clone(&watcher_saw);
    let ex2 = ex.clone();
    let (tx2, rx2) = mpsc::channel();
    ex.spawn(async move {
        let other: mini_executor::JoinHandle<()> = rx2.recv().unwrap();
        w2.set(Some(other.await.is_none()));
        drop(ex2);
    });
    let decoy = ex.spawn(async {});
    tx2.send(decoy).unwrap();
    tx.send(h).unwrap();
    ex.run_until_stalled();
    assert_eq!(Rc::strong_count(&token), 1);
    assert_eq!(watcher_saw.get(), Some(false));
    assert_eq!(ex.active(), 0);
}

#[test]
fn detached_tasks_keep_running() {
    let ex = Executor::new();
    let n = Rc::new(Cell::new(0));
    let n2 = Rc::clone(&n);
    drop(ex.spawn(async move {
        yield_now().await;
        n2.set(5);
    }));
    ex.run_until_stalled();
    assert_eq!(n.get(), 5);
}
