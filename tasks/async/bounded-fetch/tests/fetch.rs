// OXIDEBENCH-CANARY-9838fee881514ffa9109a758405fb209
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bounded_fetch::{FetchError, fetch_all};
use tokio::time::{Instant, sleep};

const LONG: Duration = Duration::from_secs(60);

#[tokio::test(start_paused = true)]
async fn results_follow_input_order() {
    // Later ids finish first.
    let out = fetch_all(vec![5, 4, 3, 2, 1], 5, LONG, |id| async move {
        sleep(Duration::from_millis(u64::from(id) * 10)).await;
        Ok::<_, FetchError>(id * 100)
    })
    .await;
    let values: Vec<u32> = out.into_iter().map(Result::unwrap).collect();
    assert_eq!(values, vec![500, 400, 300, 200, 100]);
}

#[tokio::test(start_paused = true)]
async fn never_more_than_limit_in_flight() {
    let in_flight = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let (f, p) = (Arc::clone(&in_flight), Arc::clone(&peak));
    let out = fetch_all((0..12).collect(), 3, LONG, move |id| {
        let (f, p) = (Arc::clone(&f), Arc::clone(&p));
        async move {
            let now = f.fetch_add(1, Ordering::SeqCst) + 1;
            p.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(10 + u64::from(id % 4) * 5)).await;
            f.fetch_sub(1, Ordering::SeqCst);
            Ok::<_, FetchError>(id)
        }
    })
    .await;
    assert_eq!(out.len(), 12);
    assert_eq!(peak.load(Ordering::SeqCst), 3);
}

#[tokio::test(start_paused = true)]
async fn slots_are_refilled_immediately() {
    // With limit 2: ids 0 and 1 start; 0 takes 100ms, 1 takes 10ms.
    // 2 and 3 (10ms each) should run while 0 is still going, so the whole
    // thing takes about 100ms, not 110ms or more.
    let start = Instant::now();
    let durations = [100_u64, 10, 10, 10];
    fetch_all(vec![0, 1, 2, 3], 2, LONG, move |id| async move {
        sleep(Duration::from_millis(durations[id as usize])).await;
        Ok::<_, FetchError>(())
    })
    .await;
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(100), "{took:?}");
    assert!(took < Duration::from_millis(110), "{took:?}");
}

#[tokio::test(start_paused = true)]
async fn timeouts_errors_and_panics() {
    let out = fetch_all(
        vec![1, 2, 3, 4],
        2,
        Duration::from_millis(50),
        |id| async move {
            match id {
                1 => Ok(1),
                2 => {
                    sleep(Duration::from_millis(500)).await;
                    Ok(2)
                }
                3 => Err(FetchError::Failed(format!("id {id} not found"))),
                _ => panic!("fetch {id} blew up"),
            }
        },
    )
    .await;
    assert_eq!(
        out,
        vec![
            Ok(1),
            Err(FetchError::Timeout),
            Err(FetchError::Failed("id 3 not found".into())),
            Err(FetchError::Panicked),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn zero_limit_means_one() {
    let in_flight = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let (f, p) = (Arc::clone(&in_flight), Arc::clone(&peak));
    let out = fetch_all(vec![1, 2, 3], 0, LONG, move |id| {
        let (f, p) = (Arc::clone(&f), Arc::clone(&p));
        async move {
            let now = f.fetch_add(1, Ordering::SeqCst) + 1;
            p.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(5)).await;
            f.fetch_sub(1, Ordering::SeqCst);
            Ok::<_, FetchError>(id)
        }
    })
    .await;
    assert_eq!(out, vec![Ok(1), Ok(2), Ok(3)]);
    assert_eq!(peak.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn each_id_fetched_once_and_empty_input() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = Arc::clone(&calls);
    let out = fetch_all(vec![7; 6], 4, LONG, move |id| {
        c.fetch_add(1, Ordering::SeqCst);
        async move { Ok::<_, FetchError>(id) }
    })
    .await;
    assert_eq!(out.len(), 6);
    assert_eq!(calls.load(Ordering::SeqCst), 6);

    let none = fetch_all(
        Vec::new(),
        4,
        LONG,
        |id| async move { Ok::<_, FetchError>(id) },
    )
    .await;
    assert!(none.is_empty());
}
