// OXIDEBENCH-CANARY-5f209d46594300ed3f0d3304bb03c490
use kv_actor::{Map, StoreError, StoreHandle, spawn_store};
use std::time::Duration;

fn map(pairs: &[(&str, &str)]) -> Map {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn assert_send_sync_clone<T: Send + Sync + Clone + 'static>() {}

#[tokio::test]
async fn basic_requests() {
    assert_send_sync_clone::<StoreHandle>();
    let (h, _task) = spawn_store(map(&[("a", "1")]), 4);
    assert_eq!(h.get("a").await, Ok(Some("1".into())));
    assert_eq!(h.get("b").await, Ok(None));
    assert_eq!(h.set("b", "x").await, Ok(None));
    assert_eq!(h.set("b", "y").await, Ok(Some("x".into())));
    assert_eq!(h.remove("b").await, Ok(Some("y".into())));
    assert_eq!(h.remove("b").await, Ok(None));
    assert_eq!(h.incr("a", 41).await, Ok(42));
    assert_eq!(h.incr("new", -3).await, Ok(-3));
    h.set("s", "abc").await.unwrap();
    assert_eq!(
        h.incr("s", 1).await,
        Err(StoreError::NotANumber("abc".into()))
    );
    assert_eq!(h.get("s").await, Ok(Some("abc".into())));
    assert!(!h.is_closed());
}

#[tokio::test]
async fn concurrent_increments_are_not_lost() {
    let (h, task) = spawn_store(Map::new(), 2);
    let mut joins = Vec::new();
    for _ in 0..40 {
        let h = h.clone();
        joins.push(tokio::spawn(async move {
            for _ in 0..5 {
                h.incr("n", 1).await.unwrap();
            }
        }));
    }
    for j in joins {
        j.await.unwrap();
    }
    assert_eq!(h.get("n").await, Ok(Some("200".into())));
    drop(h);
    let final_map = tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .expect("dropping every handle stops the store")
        .unwrap();
    assert_eq!(final_map, map(&[("n", "200")]));
}

#[tokio::test]
async fn transactions_are_atomic() {
    let (h, _task) = spawn_store(map(&[("from", "100"), ("to", "0")]), 8);
    let mut joins = Vec::new();
    for _ in 0..25 {
        let h = h.clone();
        joins.push(tokio::spawn(async move {
            h.transaction(|m| {
                let from: i64 = m["from"].parse().unwrap();
                let to: i64 = m["to"].parse().unwrap();
                m.insert("from".into(), (from - 4).to_string());
                m.insert("to".into(), (to + 4).to_string());
                from - 4
            })
            .await
            .unwrap()
        }));
    }
    let mut seen = Vec::new();
    for j in joins {
        seen.push(j.await.unwrap());
    }
    seen.sort_unstable();
    assert_eq!(seen, (0..25).map(|i| i * 4).collect::<Vec<i64>>());
    let snapshot = h.transaction(|m: &mut Map| m.clone()).await.unwrap();
    assert_eq!(snapshot, map(&[("from", "0"), ("to", "100")]));
}

#[tokio::test]
async fn watching_keys() {
    let (h, _task) = spawn_store(map(&[("k", "v0")]), 4);
    let mut w = h.watch("k").await.unwrap();
    let mut other = h.watch("other").await.unwrap();
    assert_eq!(*w.borrow_and_update(), Some("v0".into()));
    assert_eq!(*other.borrow_and_update(), None);
    h.set("k", "v1").await.unwrap();
    w.changed().await.unwrap();
    assert_eq!(*w.borrow_and_update(), Some("v1".into()));
    h.transaction(|m| {
        m.remove("k");
        m.insert("other".into(), "o".into());
    })
    .await
    .unwrap();
    w.changed().await.unwrap();
    assert_eq!(*w.borrow_and_update(), None);
    other.changed().await.unwrap();
    assert_eq!(*other.borrow_and_update(), Some("o".into()));
    h.incr("k", 2).await.unwrap();
    w.changed().await.unwrap();
    assert_eq!(*w.borrow(), Some("2".into()));
    let w2 = h.watch("k").await.unwrap();
    assert_eq!(*w2.borrow(), Some("2".into()));
    h.get("k").await.unwrap();
    assert!(!w.has_changed().unwrap(), "reads don't notify");
}

#[tokio::test]
async fn shutdown_finishes_queued_work_then_refuses() {
    let (h, task) = spawn_store(Map::new(), 16);
    let h2 = h.clone();
    let queued = tokio::spawn(async move { h2.set("late", "yes").await });
    tokio::task::yield_now().await;
    h.shutdown().await.unwrap();
    assert!(h.is_closed());
    assert_eq!(queued.await.unwrap(), Ok(None));
    assert_eq!(h.get("late").await, Err(StoreError::Closed));
    assert_eq!(h.set("x", "y").await, Err(StoreError::Closed));
    assert_eq!(h.transaction(|_| 1).await, Err(StoreError::Closed));
    assert_eq!(h.shutdown().await, Err(StoreError::Closed));
    assert_eq!(task.await.unwrap(), map(&[("late", "yes")]));
}

#[tokio::test]
async fn a_panicking_transaction_closes_the_store() {
    let (h, task) = spawn_store(Map::new(), 4);
    let r = h.transaction(|_| -> u8 { panic!("boom") }).await;
    assert_eq!(r, Err(StoreError::Closed));
    assert!(task.await.is_err());
    assert_eq!(h.get("a").await, Err(StoreError::Closed));
}
