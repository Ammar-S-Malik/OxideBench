// OXIDEBENCH-CANARY-b023bb7321e91165c081618fc05ef197
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use first_ok::{FirstOkError, first_ok};
use tokio::time::{Instant, sleep};

type Job = Pin<Box<dyn Future<Output = Result<u32, String>> + Send>>;

fn after(ms: u64, r: Result<u32, &str>) -> Job {
    let r = r.map_err(str::to_string);
    Box::pin(async move {
        sleep(Duration::from_millis(ms)).await;
        r
    })
}

fn tracked(ms: u64, r: Result<u32, &str>, finished: &Arc<AtomicUsize>) -> Job {
    let r = r.map_err(str::to_string);
    let finished = Arc::clone(finished);
    Box::pin(async move {
        sleep(Duration::from_millis(ms)).await;
        finished.fetch_add(1, Ordering::SeqCst);
        r
    })
}

const LONG: Duration = Duration::from_secs(60);

#[tokio::test(start_paused = true)]
async fn returns_fastest_success() {
    let start = Instant::now();
    let jobs = vec![after(300, Ok(1)), after(100, Ok(2)), after(200, Ok(3))];
    assert_eq!(first_ok(jobs, LONG).await, Ok(2));
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}

#[tokio::test(start_paused = true)]
async fn skips_failures_that_finish_first() {
    let start = Instant::now();
    let jobs = vec![after(10, Err("a")), after(50, Ok(9)), after(20, Err("b"))];
    assert_eq!(first_ok(jobs, LONG).await, Ok(9));
    assert_eq!(start.elapsed(), Duration::from_millis(50));
}

#[tokio::test(start_paused = true)]
async fn runs_concurrently() {
    let start = Instant::now();
    let jobs = vec![
        after(100, Err("a")),
        after(100, Err("b")),
        after(100, Err("c")),
        after(100, Ok(4)),
    ];
    assert_eq!(first_ok(jobs, LONG).await, Ok(4));
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}

#[tokio::test(start_paused = true)]
async fn all_failed_keeps_input_order() {
    let jobs = vec![
        after(30, Err("first")),
        after(10, Err("second")),
        after(20, Err("third")),
    ];
    assert_eq!(
        first_ok(jobs, LONG).await,
        Err(FirstOkError::AllFailed(vec![
            "first".to_string(),
            "second".to_string(),
            "third".to_string()
        ]))
    );
}

#[tokio::test(start_paused = true)]
async fn empty_input() {
    let jobs: Vec<Job> = Vec::new();
    assert_eq!(first_ok(jobs, LONG).await, Err(FirstOkError::Empty));
}

#[tokio::test(start_paused = true)]
async fn timeout_reports_errors_in_arrival_order() {
    let start = Instant::now();
    let jobs = vec![
        after(400, Ok(1)),
        after(30, Err("late")),
        after(10, Err("early")),
        after(500, Err("never")),
    ];
    assert_eq!(
        first_ok(jobs, Duration::from_millis(100)).await,
        Err(FirstOkError::TimedOut(vec![
            "early".to_string(),
            "late".to_string()
        ]))
    );
    assert_eq!(start.elapsed(), Duration::from_millis(100));
}

#[tokio::test(start_paused = true)]
async fn losers_are_cancelled_after_success() {
    let finished = Arc::new(AtomicUsize::new(0));
    let jobs = vec![
        tracked(10, Ok(1), &finished),
        tracked(1_000, Ok(2), &finished),
        tracked(2_000, Err("x"), &finished),
    ];
    assert_eq!(first_ok(jobs, LONG).await, Ok(1));
    sleep(Duration::from_secs(10)).await;
    assert_eq!(
        finished.load(Ordering::SeqCst),
        1,
        "the slower futures must be stopped"
    );
}

#[tokio::test(start_paused = true)]
async fn everything_is_cancelled_after_timeout() {
    let finished = Arc::new(AtomicUsize::new(0));
    let jobs = vec![
        tracked(1_000, Ok(1), &finished),
        tracked(2_000, Ok(2), &finished),
    ];
    assert_eq!(
        first_ok(jobs, Duration::from_millis(50)).await,
        Err(FirstOkError::TimedOut(Vec::new()))
    );
    sleep(Duration::from_secs(10)).await;
    assert_eq!(finished.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn dropping_the_call_cancels_the_futures() {
    let finished = Arc::new(AtomicUsize::new(0));
    let jobs = vec![
        tracked(1_000, Ok(1), &finished),
        tracked(1_000, Ok(2), &finished),
    ];
    let call = first_ok(jobs, LONG);
    let outer = tokio::time::timeout(Duration::from_millis(10), call).await;
    assert!(outer.is_err());
    sleep(Duration::from_secs(10)).await;
    assert_eq!(finished.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
#[should_panic(expected = "job exploded")]
async fn a_panic_is_passed_on() {
    let jobs: Vec<Job> = vec![
        Box::pin(async {
            sleep(Duration::from_millis(5)).await;
            panic!("job exploded");
        }),
        after(1_000, Ok(1)),
    ];
    let _ = first_ok(jobs, LONG).await;
}

#[tokio::test(start_paused = true)]
async fn works_with_non_boxed_futures() {
    let jobs: Vec<_> = (0..5u32)
        .map(|i| async move {
            sleep(Duration::from_millis(u64::from(10 * (5 - i)))).await;
            if i % 2 == 0 { Ok(i) } else { Err(i) }
        })
        .collect();
    assert_eq!(first_ok(jobs, LONG).await, Ok(4));
}
