// OXIDEBENCH-CANARY-f2c90700e55bcf2c1e33126c8a718d5a
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

use dyn_async_trait::{DynStorage, MemStorage, Prefixed, Storage, copy_key, total_size};

struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(NoopWake));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        thread::yield_now();
    }
}

fn assert_send<T: Send>(t: T) -> T {
    t
}

/// A user's own store, written with plain `async fn`.
#[derive(Default)]
struct Logged {
    data: Mutex<BTreeMap<String, Vec<u8>>>,
    calls: AtomicUsize,
}

/// A future that is pending once before finishing, like real I/O.
async fn yield_once() {
    let mut done = false;
    std::future::poll_fn(|cx| {
        if done {
            Poll::Ready(())
        } else {
            done = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await;
}

impl Storage for Logged {
    async fn get(&self, key: &str) -> Option<Vec<u8>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        yield_once().await;
        self.data.lock().unwrap().get(key).cloned()
    }

    async fn put(&self, key: &str, value: Vec<u8>) {
        self.calls.fetch_add(1, Ordering::SeqCst);
        yield_once().await;
        self.data.lock().unwrap().insert(key.to_owned(), value);
    }

    async fn delete(&self, key: &str) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.data.lock().unwrap().remove(key).is_some()
    }
}

#[test]
fn user_stores_write_async_fn() {
    let s = Logged::default();
    block_on(s.put("a", vec![1, 2]));
    assert_eq!(block_on(s.get("a")), Some(vec![1, 2]));
    assert_eq!(block_on(s.get_or("b", vec![9])), vec![9]);
    assert!(block_on(s.delete("a")));
    assert!(!block_on(s.delete("a")));
    assert_eq!(s.calls.load(Ordering::SeqCst), 5);
}

#[test]
fn futures_are_send_even_in_generic_code() {
    fn check<S: Storage>(s: &S) {
        assert_send(s.get("k"));
        assert_send(s.put("k", vec![]));
        assert_send(s.delete("k"));
        assert_send(s.get_or("k", vec![]));
    }
    check(&MemStorage::new());
    check(&Logged::default());
    check(&Prefixed {
        inner: Logged::default(),
        prefix: "p/".into(),
    });
    let a = MemStorage::new();
    let b = Logged::default();
    assert_send(copy_key(&a, &b, "k"));
}

#[test]
fn work_can_move_to_another_thread() {
    let store = Arc::new(Prefixed {
        inner: MemStorage::new(),
        prefix: "user/".into(),
    });
    let s2 = Arc::clone(&store);
    thread::spawn(move || block_on(async move { s2.put("ann", b"hi".to_vec()).await }))
        .join()
        .unwrap();
    assert_eq!(block_on(store.inner.get("user/ann")), Some(b"hi".to_vec()));
    assert_eq!(block_on(store.get("ann")), Some(b"hi".to_vec()));
    assert_eq!(block_on(store.get("user/ann")), None);
}

#[test]
fn stores_chosen_at_run_time() {
    let mem = MemStorage::new();
    block_on(mem.put("k", vec![1, 2, 3]));
    let logged = Logged::default();
    block_on(logged.put("k", vec![4]));
    let stores: Vec<Box<dyn DynStorage>> = vec![
        Box::new(mem),
        Box::new(logged),
        Box::new(Prefixed {
            inner: MemStorage::new(),
            prefix: "x".into(),
        }),
    ];
    assert_eq!(block_on(total_size(&stores, "k")), 4);
    let fut = assert_send(stores[2].put_boxed("k", vec![0; 10]));
    block_on(fut);
    assert_eq!(block_on(total_size(&stores, "k")), 14);
    assert!(block_on(stores[0].delete_boxed("k")));
    assert_eq!(block_on(stores[1].get_boxed("k")), Some(vec![4]));
}

#[test]
fn boxed_stores_work_in_generic_code() {
    let a: Box<dyn DynStorage> = Box::new(Logged::default());
    let b: Box<dyn DynStorage> = Box::new(MemStorage::new());
    block_on(a.put("x", vec![7]));
    assert!(block_on(copy_key(&a, &b, "x")));
    assert!(!block_on(copy_key(&a, &b, "missing")));
    assert_eq!(block_on(b.get_or("x", vec![])), vec![7]);
    let nested = Prefixed {
        inner: b,
        prefix: "n:".into(),
    };
    block_on(nested.put("y", vec![1]));
    assert_eq!(block_on(nested.inner.get("n:y")), Some(vec![1]));
}
