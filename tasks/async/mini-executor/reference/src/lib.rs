//! A small single-threaded executor: spawn tasks, join or abort them, and
//! run until a future completes. Wakers may be used from any thread.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

type BoxFuture = Pin<Box<dyn Future<Output = ()>>>;

#[derive(Default)]
struct ReadyQueue {
    order: VecDeque<usize>,
    queued: HashSet<usize>,
}

/// State shared with wakers, which may live on other threads.
#[derive(Default)]
struct Shared {
    ready: Mutex<ReadyQueue>,
    sleeper: Mutex<Option<Thread>>,
}

impl Shared {
    fn schedule(&self, id: usize) {
        let mut q = self.ready.lock().unwrap();
        if q.queued.insert(id) {
            q.order.push_back(id);
        }
        drop(q);
        self.unpark();
    }

    fn unpark(&self) {
        if let Some(t) = self.sleeper.lock().unwrap().as_ref() {
            t.unpark();
        }
    }

    fn pop(&self) -> Option<usize> {
        let mut q = self.ready.lock().unwrap();
        let id = q.order.pop_front()?;
        q.queued.remove(&id);
        Some(id)
    }

    fn is_empty(&self) -> bool {
        self.ready.lock().unwrap().order.is_empty()
    }
}

struct TaskWaker {
    id: usize,
    shared: Arc<Shared>,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.shared.schedule(self.id);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.shared.schedule(self.id);
    }
}

struct MainWaker {
    woken: AtomicBool,
    shared: Arc<Shared>,
}

impl Wake for MainWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.woken.store(true, Ordering::SeqCst);
        self.shared.unpark();
    }
}

struct Inner {
    tasks: RefCell<HashMap<usize, BoxFuture>>,
    aborted: RefCell<HashSet<usize>>,
    next_id: Cell<usize>,
    shared: Arc<Shared>,
}

/// A handle to the executor; clones share it, so tasks can spawn tasks.
#[derive(Clone)]
pub struct Executor {
    inner: Rc<Inner>,
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

struct JoinState<T> {
    result: Option<T>,
    finished: bool,
    waker: Option<Waker>,
}

/// Resolves to `Some(output)` when the task finishes, or `None` if it was
/// aborted. Dropping the handle lets the task run on, detached.
pub struct JoinHandle<T> {
    id: usize,
    state: Rc<RefCell<JoinState<T>>>,
    exec: Weak<Inner>,
}

impl<T> JoinHandle<T> {
    /// Whether the task has finished or been aborted.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.state.borrow().finished
    }

    /// Stops the task: its future is dropped without being polled again.
    /// Does nothing if it already finished.
    pub fn abort(&self) {
        if self.state.borrow().finished {
            return;
        }
        if let Some(exec) = self.exec.upgrade() {
            let removed = exec.tasks.borrow_mut().remove(&self.id);
            if removed.is_none() {
                // It is running right now: drop it when its poll returns.
                exec.aborted.borrow_mut().insert(self.id);
            }
            drop(removed);
        }
        let waker = {
            let mut st = self.state.borrow_mut();
            st.finished = true;
            st.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Future for JoinHandle<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut st = self.state.borrow_mut();
        if st.finished {
            return Poll::Ready(st.result.take());
        }
        st.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl Executor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Rc::new(Inner {
                tasks: RefCell::new(HashMap::new()),
                aborted: RefCell::new(HashSet::new()),
                next_id: Cell::new(0),
                shared: Arc::new(Shared::default()),
            }),
        }
    }

    /// Starts running `future` as a task the next time the executor runs.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        let id = self.inner.next_id.get();
        self.inner.next_id.set(id + 1);
        let state = Rc::new(RefCell::new(JoinState {
            result: None,
            finished: false,
            waker: None,
        }));
        let slot = Rc::clone(&state);
        let task = async move {
            let out = future.await;
            let waker = {
                let mut st = slot.borrow_mut();
                st.result = Some(out);
                st.finished = true;
                st.waker.take()
            };
            if let Some(w) = waker {
                w.wake();
            }
        };
        self.inner.tasks.borrow_mut().insert(id, Box::pin(task));
        self.inner.shared.schedule(id);
        JoinHandle {
            id,
            state,
            exec: Rc::downgrade(&self.inner),
        }
    }

    /// Number of tasks that have not finished or been aborted.
    #[must_use]
    pub fn active(&self) -> usize {
        self.inner.tasks.borrow().len()
    }

    /// Polls woken tasks, oldest wake first, until none is ready. Returns
    /// how many polls it made.
    pub fn run_until_stalled(&self) -> usize {
        let mut polls = 0;
        while let Some(id) = self.inner.shared.pop() {
            let Some(mut fut) = self.inner.tasks.borrow_mut().remove(&id) else {
                continue;
            };
            polls += 1;
            let waker = Waker::from(Arc::new(TaskWaker {
                id,
                shared: Arc::clone(&self.inner.shared),
            }));
            let mut cx = Context::from_waker(&waker);
            if fut.as_mut().poll(&mut cx).is_pending() {
                if self.inner.aborted.borrow_mut().remove(&id) {
                    drop(fut);
                } else {
                    self.inner.tasks.borrow_mut().insert(id, fut);
                }
            }
        }
        polls
    }

    /// Runs `future` to completion on this thread, running spawned tasks
    /// while it waits. Sleeps when nothing is ready until a waker fires.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        let shared = &self.inner.shared;
        let previous = shared.sleeper.lock().unwrap().replace(thread::current());
        let main = Arc::new(MainWaker {
            woken: AtomicBool::new(true),
            shared: Arc::clone(shared),
        });
        let waker = Waker::from(Arc::clone(&main));
        let mut cx = Context::from_waker(&waker);
        let out = loop {
            if main.woken.swap(false, Ordering::SeqCst)
                && let Poll::Ready(out) = future.as_mut().poll(&mut cx)
            {
                break out;
            }
            self.run_until_stalled();
            if !main.woken.load(Ordering::SeqCst) && shared.is_empty() {
                thread::park();
            }
        };
        *shared.sleeper.lock().unwrap() = previous;
        out
    }
}

/// Lets other ready tasks run before continuing.
pub fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    std::future::poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}
