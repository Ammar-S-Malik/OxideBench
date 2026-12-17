// OXIDEBENCH-CANARY-783c1ac214076e2e9b7ff2a0433cf090
use std::future::{Future, pending, ready};
use std::pin::Pin;
use std::task::{Context, Poll};

use async_closures::{map_all, now_or_never, retry};

/// Pending on the first poll, ready with 7 on the next.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
        if self.0 {
            Poll::Ready(7)
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[test]
fn now_or_never_returns_ready_values() {
    assert_eq!(now_or_never(ready(5)), Some(5));
    assert_eq!(now_or_never(async { 1 + 1 }), Some(2));
}

#[test]
fn now_or_never_polls_only_once() {
    assert_eq!(now_or_never(pending::<i32>()), None);
    assert_eq!(now_or_never(YieldOnce(false)), None);
    assert_eq!(now_or_never(YieldOnce(true)), Some(7));
}

#[test]
fn retry_stops_at_the_first_success() {
    let mut seen = Vec::new();
    let r = now_or_never(retry(5, async |i| {
        seen.push(i);
        if i < 2 {
            Err(format!("fail {i}"))
        } else {
            Ok(i * 10)
        }
    }));
    assert_eq!(r, Some(Ok(20)));
    assert_eq!(seen, [0, 1, 2]);
}

#[test]
fn retry_collects_every_error() {
    let mut calls = 0;
    let r: Option<Result<(), Vec<usize>>> = now_or_never(retry(3, async |i| {
        calls += 1;
        Err(i)
    }));
    assert_eq!(r, Some(Err(vec![0, 1, 2])));
    assert_eq!(calls, 3);
}

#[test]
fn retry_with_zero_attempts() {
    let r = now_or_never(retry(0, async |_| Ok::<u8, ()>(1)));
    assert_eq!(r, Some(Err(vec![])));
}

#[test]
fn retry_closure_borrows_across_await() {
    let mut log = String::new();
    let r = now_or_never(retry(4, async |i| {
        let n = async { i + 1 }.await;
        log.push_str(&n.to_string());
        let m = ready(n).await;
        if m == 3 { Ok(m) } else { Err(()) }
    }));
    assert_eq!(r, Some(Ok(3)));
    assert_eq!(log, "123");
}

#[test]
fn retry_is_pending_while_op_is() {
    let r = now_or_never(retry(3, async |_| {
        YieldOnce(false).await;
        Ok::<_, ()>(())
    }));
    assert_eq!(r, None);
}

#[test]
fn map_all_keeps_order_and_state() {
    let mut seen = Vec::new();
    let out = now_or_never(map_all(vec!["a", "bb", "ccc"], async |s| {
        seen.push(s);
        s.len()
    }));
    assert_eq!(out, Some(vec![1, 2, 3]));
    assert_eq!(seen, ["a", "bb", "ccc"]);
}

#[test]
fn map_all_takes_items_by_value() {
    let base = String::from("x");
    let items = vec![String::from("1"), String::from("2")];
    let out = now_or_never(map_all(items, async |s| format!("{base}{s}")));
    assert_eq!(out, Some(vec!["x1".to_string(), "x2".to_string()]));
}

#[test]
fn map_all_counts_calls() {
    let mut calls = 0u32;
    let out = now_or_never(map_all(vec![1u8, 2, 3], async |x| {
        calls += 1;
        let y = ready(x).await;
        u32::from(y) * calls
    }));
    assert_eq!(out, Some(vec![1, 4, 9]));
    assert_eq!(calls, 3);
}

#[test]
fn map_all_empty() {
    let out = now_or_never(map_all(Vec::<u8>::new(), async |x| x));
    assert_eq!(out, Some(vec![]));
}
