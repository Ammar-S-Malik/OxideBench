// OXIDEBENCH-CANARY-01077694b6a40aab618fc12ab9d86f0b
use async_jobs::{JobResult, Runner};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::time::{Instant, sleep};

fn runner() -> Runner {
    let mut r = Runner::new();
    r.register("double", |n| async move { Ok(n * 2) });
    r.register("slow_square", |n| async move {
        sleep(Duration::from_millis(100)).await;
        Ok(n * n)
    });
    r.register("fail_odd", |n| async move {
        if n % 2 == 1 {
            Err(format!("{n} is odd"))
        } else {
            Ok(n)
        }
    });
    r
}

fn assert_send<T: Send>(_: &T) {}

#[tokio::test]
async fn running_and_caching() {
    let r = runner();
    assert_eq!(r.run("double", 21).await, Ok(42));
    assert_eq!(r.run("double", 21).await, Ok(42));
    assert_eq!(r.run("fail_odd", 3).await, Err("3 is odd".into()));
    assert_eq!(r.run("fail_odd", 3).await, Err("3 is odd".into()));
    assert_eq!(r.run("nope", 1).await, Err("no handler: nope".into()));
    assert_eq!(r.runs(), ["double(21)", "fail_odd(3)"]);
    r.clear_cache();
    assert_eq!(r.run("double", 21).await, Ok(42));
    assert_eq!(r.runs().len(), 3);
    let fut = r.run("double", 1);
    assert_send(&fut);
    fut.await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn run_all_is_concurrent_and_ordered() {
    let r = runner();
    let start = Instant::now();
    let out: Vec<JobResult> = r
        .run_all(&[
            ("slow_square", 3),
            ("double", 5),
            ("slow_square", 4),
            ("fail_odd", 7),
        ])
        .await;
    assert_eq!(out, [Ok(9), Ok(10), Ok(16), Err("7 is odd".into())]);
    assert!(
        start.elapsed() < Duration::from_millis(150),
        "jobs ran one after another"
    );
    let again = r.run_all(&[("slow_square", 3)]).await;
    assert_eq!(again, [Ok(9)]);
    assert_eq!(r.runs().len(), 4, "cached results are reused");
}

#[tokio::test(start_paused = true)]
async fn the_cache_lock_is_not_held_while_a_job_runs() {
    let r = runner();
    let slow = {
        let r = r.clone();
        tokio::spawn(async move { r.run("slow_square", 9).await })
    };
    tokio::task::yield_now().await;
    let quick = tokio::time::timeout(Duration::from_millis(10), r.run("double", 2)).await;
    assert_eq!(
        quick,
        Ok(Ok(4)),
        "a quick job finishes while a slow one runs"
    );
    assert_eq!(slow.await.unwrap(), Ok(81));
}

#[tokio::test]
async fn handlers_can_capture_shared_state() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut r = Runner::new();
    let c = Arc::clone(&calls);
    r.register("count", move |n| {
        let c = Arc::clone(&c);
        async move {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(n + 1)
        }
    });
    let jobs: Vec<(&str, u64)> = (0..10).map(|i| ("count", i % 5)).collect();
    let out = r.run_all(&jobs).await;
    assert_eq!(out.len(), 10);
    assert_eq!(out[7], Ok(3));
    assert!(calls.load(Ordering::SeqCst) >= 5);
    let owned = Runner::clone(&r);
    let handle = tokio::spawn(async move { owned.run_all(&[("count", 99)]).await });
    assert_eq!(handle.await.unwrap(), [Ok(100)]);
}
