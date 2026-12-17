// OXIDEBENCH-CANARY-f86305844dcc07fbe57a1f5022f667e6
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use buffered_map::{buffered_map, buffered_map_timeout, try_buffered_map};
use tokio::time::{Instant, sleep};

struct Gauge {
    now: AtomicUsize,
    max: AtomicUsize,
}

impl Gauge {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            now: AtomicUsize::new(0),
            max: AtomicUsize::new(0),
        })
    }
    fn enter(&self) {
        let n = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.max.fetch_max(n, Ordering::SeqCst);
    }
    fn leave(&self) {
        self.now.fetch_sub(1, Ordering::SeqCst);
    }
}

struct DropCount(Arc<AtomicUsize>);

impl Drop for DropCount {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test(start_paused = true)]
async fn keeps_input_order_and_limits_concurrency() {
    let gauge = Gauge::new();
    let start = Instant::now();
    let delays = vec![50u64, 10, 40, 20, 30, 5, 25];
    let g = Arc::clone(&gauge);
    let out = buffered_map(delays.clone(), 3, move |ms| {
        let g = Arc::clone(&g);
        async move {
            g.enter();
            sleep(Duration::from_millis(ms)).await;
            g.leave();
            ms * 2
        }
    })
    .await;
    assert_eq!(out, delays.iter().map(|d| d * 2).collect::<Vec<_>>());
    assert_eq!(gauge.max.load(Ordering::SeqCst), 3);
    // 3 slots: 50 | 10,20,5,25(ends 60) | 40,30(ends 70) -> 70 ms in total.
    assert_eq!(start.elapsed(), Duration::from_millis(70));
}

#[tokio::test(start_paused = true)]
async fn calls_f_only_when_a_slot_is_free() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&calls);
    let seen = Arc::clone(&calls);
    let out = buffered_map((0..6).collect(), 2, move |i: u64| {
        let made = c.fetch_add(1, Ordering::SeqCst);
        assert!(made < 2 || made <= usize::try_from(i).unwrap());
        async move {
            sleep(Duration::from_millis(10)).await;
            i
        }
    });
    let handle = tokio::spawn(out);
    sleep(Duration::from_millis(5)).await;
    assert_eq!(
        seen.load(Ordering::SeqCst),
        2,
        "only `limit` futures made up front"
    );
    assert_eq!(handle.await.unwrap(), (0..6).collect::<Vec<_>>());
    assert_eq!(seen.load(Ordering::SeqCst), 6);
}

#[tokio::test]
async fn empty_input_and_limit_larger_than_input() {
    let out: Vec<u8> = buffered_map(Vec::<u8>::new(), 4, |x| async move { x }).await;
    assert!(out.is_empty());
    let out = buffered_map(vec![1, 2], 100, |x| async move { x + 1 }).await;
    assert_eq!(out, [2, 3]);
}

#[tokio::test(start_paused = true)]
async fn try_version_succeeds_in_order() {
    let r: Result<Vec<String>, String> = try_buffered_map(vec![3u64, 1, 2], 2, |ms| async move {
        sleep(Duration::from_millis(ms)).await;
        Ok(format!("{ms}"))
    })
    .await;
    assert_eq!(r.unwrap(), ["3", "1", "2"]);
}

#[tokio::test(start_paused = true)]
async fn first_error_cancels_the_rest() {
    let started = Arc::new(AtomicUsize::new(0));
    let dropped = Arc::new(AtomicUsize::new(0));
    let finished = Arc::new(AtomicUsize::new(0));
    let (s, d, f) = (
        Arc::clone(&started),
        Arc::clone(&dropped),
        Arc::clone(&finished),
    );
    let start = Instant::now();
    let r: Result<Vec<u64>, String> = try_buffered_map((0..10).collect(), 3, move |i: u64| {
        s.fetch_add(1, Ordering::SeqCst);
        let guard = DropCount(Arc::clone(&d));
        let f = Arc::clone(&f);
        async move {
            let _guard = guard;
            if i == 1 {
                sleep(Duration::from_millis(15)).await;
                return Err(format!("item {i} failed"));
            }
            sleep(Duration::from_millis(100)).await;
            f.fetch_add(1, Ordering::SeqCst);
            Ok(i)
        }
    })
    .await;
    assert_eq!(r, Err("item 1 failed".to_string()));
    assert_eq!(
        start.elapsed(),
        Duration::from_millis(15),
        "returns at once"
    );
    tokio::task::yield_now().await;
    sleep(Duration::from_millis(1)).await;
    assert_eq!(
        started.load(Ordering::SeqCst),
        3,
        "nothing new after the error"
    );
    assert_eq!(dropped.load(Ordering::SeqCst), 3, "running tasks cancelled");
    sleep(Duration::from_millis(500)).await;
    assert_eq!(finished.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn timeouts_give_none() {
    let start = Instant::now();
    let out = buffered_map_timeout(
        vec![10u64, 500, 20, 1000],
        2,
        Duration::from_millis(100),
        |ms| async move {
            sleep(Duration::from_millis(ms)).await;
            ms
        },
    )
    .await;
    assert_eq!(out, [Some(10), None, Some(20), None]);
    // slot A: 10, 20, then 1000 cut at 100 -> ends 130; slot B: 500 cut at 100.
    assert_eq!(start.elapsed(), Duration::from_millis(130));
}

#[tokio::test]
#[should_panic(expected = "boom")]
async fn task_panics_are_passed_on() {
    let _ = buffered_map(vec![1, 2, 3], 2, |x| async move {
        assert!(x != 2, "boom");
        x
    })
    .await;
}

#[tokio::test]
#[should_panic(expected = "limit")]
async fn zero_limit_panics() {
    let _ = buffered_map(vec![1], 0, |x| async move { x }).await;
}
