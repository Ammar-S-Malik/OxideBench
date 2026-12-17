// OXIDEBENCH-CANARY-c97a01cb15fd5705a60df500a5773efe
use std::cell::RefCell;
use std::time::Duration;

use retry_backoff::{AttemptError, Backoff, RetryError, retry, retry_with_timeout};
use tokio::time::Instant;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn policy(attempts: u32) -> Backoff {
    Backoff {
        initial: ms(100),
        factor: 2,
        max_delay: ms(500),
        max_attempts: attempts,
    }
}

#[test]
fn delay_schedule() {
    assert_eq!(
        policy(6).delays(),
        [ms(100), ms(200), ms(400), ms(500), ms(500)]
    );
    assert!(policy(1).delays().is_empty());
    assert!(policy(0).delays().is_empty());
    let flat = Backoff {
        initial: ms(50),
        factor: 1,
        max_delay: ms(60),
        max_attempts: 3,
    };
    assert_eq!(flat.delays(), [ms(50), ms(50)]);
    let capped = Backoff {
        initial: ms(900),
        factor: 3,
        max_delay: ms(500),
        max_attempts: 3,
    };
    assert_eq!(capped.delays(), [ms(500), ms(500)]);
}

#[test]
fn huge_numbers_do_not_overflow() {
    let p = Backoff {
        initial: Duration::from_secs(u64::MAX / 2),
        factor: u32::MAX,
        max_delay: Duration::MAX,
        max_attempts: 4,
    };
    assert_eq!(
        p.delays(),
        [
            Duration::from_secs(u64::MAX / 2),
            Duration::MAX,
            Duration::MAX
        ]
    );
    let many = Backoff {
        initial: ms(1),
        factor: 10,
        max_delay: Duration::from_secs(60),
        max_attempts: 1000,
    };
    assert_eq!(many.delays().len(), 999);
    assert_eq!(*many.delays().last().unwrap(), Duration::from_secs(60));
}

#[tokio::test(start_paused = true)]
async fn succeeds_after_failures() {
    let start = Instant::now();
    let seen = RefCell::new(Vec::new());
    let r = retry(&policy(5), |attempt| {
        seen.borrow_mut().push((attempt, start.elapsed()));
        async move {
            if attempt < 3 {
                Err(format!("fail {attempt}"))
            } else {
                Ok(attempt * 10)
            }
        }
    })
    .await;
    assert_eq!(r, Ok(30));
    assert_eq!(*seen.borrow(), [(1, ms(0)), (2, ms(100)), (3, ms(300))]);
    assert_eq!(start.elapsed(), ms(300));
}

#[tokio::test(start_paused = true)]
async fn gives_up_without_a_final_sleep() {
    let start = Instant::now();
    let r: Result<(), _> = retry(&policy(4), |a| async move { Err(a) }).await;
    assert_eq!(
        r,
        Err(RetryError {
            attempts: 4,
            last: Some(4)
        })
    );
    assert_eq!(start.elapsed(), ms(100 + 200 + 400));
}

#[tokio::test(start_paused = true)]
async fn zero_attempts() {
    let calls = RefCell::new(0);
    let r: Result<u8, RetryError<u8>> = retry(&policy(0), |_| {
        *calls.borrow_mut() += 1;
        async { Ok(1) }
    })
    .await;
    assert_eq!(
        r,
        Err(RetryError {
            attempts: 0,
            last: None
        })
    );
    assert_eq!(*calls.borrow(), 0);
}

#[tokio::test(start_paused = true)]
async fn slow_attempts_time_out() {
    let start = Instant::now();
    let r = retry_with_timeout(&policy(3), ms(50), |attempt| async move {
        let wait = if attempt == 3 { 10 } else { 1_000 };
        tokio::time::sleep(ms(wait)).await;
        Ok::<_, String>(attempt)
    })
    .await;
    assert_eq!(r, Ok(3));
    assert_eq!(start.elapsed(), ms(50 + 100 + 50 + 200 + 10));
}

#[tokio::test(start_paused = true)]
async fn timeout_and_failure_errors() {
    let r: Result<(), _> = retry_with_timeout(&policy(2), ms(20), |attempt| async move {
        if attempt == 1 {
            tokio::time::sleep(ms(30)).await;
        }
        Err("boom")
    })
    .await;
    assert_eq!(
        r,
        Err(RetryError {
            attempts: 2,
            last: Some(AttemptError::Failed("boom"))
        })
    );
    let r: Result<(), RetryError<AttemptError<()>>> =
        retry_with_timeout(&policy(1), ms(5), |_| std::future::pending()).await;
    assert_eq!(
        r,
        Err(RetryError {
            attempts: 1,
            last: Some(AttemptError::TimedOut)
        })
    );
}
