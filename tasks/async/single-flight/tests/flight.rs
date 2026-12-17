// OXIDEBENCH-CANARY-38f40175889174ee821da209d8d5225f
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use single_flight::{Cache, Stats};
use tokio::time::{advance, sleep};

fn slow_loader(
    calls: &Arc<AtomicU32>,
    value: u32,
    ms: u64,
) -> impl Future<Output = Result<u32, String>> + use<> {
    let calls = Arc::clone(calls);
    async move {
        calls.fetch_add(1, Ordering::SeqCst);
        sleep(Duration::from_millis(ms)).await;
        Ok(value)
    }
}

#[tokio::test(start_paused = true)]
async fn concurrent_callers_share_one_load() {
    let cache: Cache<u32> = Cache::new(Duration::from_secs(60));
    let calls = Arc::new(AtomicU32::new(0));
    let mut handles = Vec::new();
    for i in 0..5 {
        let cache = cache.clone();
        let calls = Arc::clone(&calls);
        handles.push(tokio::spawn(async move {
            cache
                .get_or_load("k", || slow_loader(&calls, 100 + i, 50))
                .await
        }));
    }
    let results: Vec<_> = futures_join(handles).await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(results.iter().all(|r| *r == Ok(100)), "{results:?}");
    assert_eq!(
        cache.stats(),
        Stats {
            hits: 0,
            joined: 4,
            loads: 1
        }
    );
    assert_eq!(cache.get_or_load("k", || async { Ok(7) }).await, Ok(100));
    assert_eq!(cache.stats().hits, 1);
    assert_eq!(cache.len(), 1);
}

async fn futures_join<T>(handles: Vec<tokio::task::JoinHandle<T>>) -> Vec<T> {
    let mut out = Vec::new();
    for h in handles {
        out.push(h.await.unwrap());
    }
    out
}

#[tokio::test(start_paused = true)]
async fn values_expire_after_the_ttl() {
    let cache = Cache::new(Duration::from_secs(10));
    assert_eq!(
        cache.get_or_load("a", || async { Ok("one") }).await,
        Ok("one")
    );
    advance(Duration::from_secs(9)).await;
    assert_eq!(
        cache.get_or_load("a", || async { Ok("two") }).await,
        Ok("one")
    );
    advance(Duration::from_secs(1)).await;
    assert!(cache.is_empty(), "expired exactly at the TTL");
    assert_eq!(
        cache.get_or_load("a", || async { Ok("three") }).await,
        Ok("three")
    );
    assert_eq!(cache.stats().loads, 2);
}

#[tokio::test(start_paused = true)]
async fn errors_are_shared_but_not_stored() {
    let cache: Cache<u32> = Cache::new(Duration::from_secs(60));
    let c2 = cache.clone();
    let first = tokio::spawn(async move {
        c2.get_or_load("x", || async {
            sleep(Duration::from_millis(30)).await;
            Err("boom".to_string())
        })
        .await
    });
    tokio::task::yield_now().await;
    let joined = cache.get_or_load("x", || async { Ok(1) }).await;
    assert_eq!(
        joined,
        Err("boom".to_string()),
        "waiters get the loader's error"
    );
    assert_eq!(first.await.unwrap(), Err("boom".to_string()));
    assert_eq!(
        cache.get_or_load("x", || async { Ok(2) }).await,
        Ok(2),
        "errors are not cached"
    );
}

#[tokio::test(start_paused = true)]
async fn different_keys_load_independently() {
    let cache: Cache<u32> = Cache::new(Duration::from_secs(60));
    let calls = Arc::new(AtomicU32::new(0));
    let start = tokio::time::Instant::now();
    let (a, b) = tokio::join!(
        cache.get_or_load("a", || slow_loader(&calls, 1, 100)),
        cache.get_or_load("b", || slow_loader(&calls, 2, 100)),
    );
    assert_eq!((a, b), (Ok(1), Ok(2)));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(
        start.elapsed() < Duration::from_millis(150),
        "loads ran at the same time"
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_load_is_taken_over() {
    let cache: Cache<u32> = Cache::new(Duration::from_secs(60));
    let calls = Arc::new(AtomicU32::new(0));
    let loader = {
        let cache = cache.clone();
        let calls = Arc::clone(&calls);
        tokio::spawn(async move {
            cache
                .get_or_load("k", || slow_loader(&calls, 1, 1_000))
                .await
        })
    };
    tokio::task::yield_now().await;
    let waiter = {
        let cache = cache.clone();
        let calls = Arc::clone(&calls);
        tokio::spawn(async move { cache.get_or_load("k", || slow_loader(&calls, 2, 50)).await })
    };
    sleep(Duration::from_millis(10)).await;
    loader.abort();
    assert!(loader.await.unwrap_err().is_cancelled());
    assert_eq!(
        waiter.await.unwrap(),
        Ok(2),
        "the waiter loads with its own loader"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(cache.get_or_load("k", || async { Ok(3) }).await, Ok(2));
}

#[tokio::test(start_paused = true)]
async fn invalidation() {
    let cache = Cache::new(Duration::from_secs(60));
    cache.get_or_load("a", || async { Ok(1u8) }).await.unwrap();
    cache.get_or_load("b", || async { Ok(2u8) }).await.unwrap();
    cache.invalidate("a");
    cache.invalidate("zzz");
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.get_or_load("a", || async { Ok(9) }).await, Ok(9));
}
