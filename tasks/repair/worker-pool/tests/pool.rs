// OXIDEBENCH-CANARY-94ce99c917c680bf69222312d954a9a6
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use worker_pool::{Pool, parallel_sum, word_counts};

#[test]
fn runs_every_job_before_join_returns() {
    let pool = Pool::new(3);
    let count = Arc::new(AtomicUsize::new(0));
    for _ in 0..50 {
        let count = Arc::clone(&count);
        pool.execute(move || {
            thread::sleep(Duration::from_millis(1));
            count.fetch_add(1, Ordering::SeqCst);
        });
    }
    pool.join();
    assert_eq!(count.load(Ordering::SeqCst), 50);
}

#[test]
fn dropping_the_pool_also_waits() {
    let count = Arc::new(AtomicUsize::new(0));
    {
        let pool = Pool::new(2);
        for _ in 0..10 {
            let count = Arc::clone(&count);
            pool.execute(move || {
                thread::sleep(Duration::from_millis(2));
                count.fetch_add(1, Ordering::SeqCst);
            });
        }
    }
    assert_eq!(count.load(Ordering::SeqCst), 10);
}

#[test]
fn jobs_run_on_several_threads() {
    let pool = Pool::new(4);
    let ids = Arc::new(Mutex::new(HashSet::new()));
    for _ in 0..40 {
        let ids = Arc::clone(&ids);
        pool.execute(move || {
            ids.lock().unwrap().insert(thread::current().id());
            thread::sleep(Duration::from_millis(5));
        });
    }
    pool.join();
    let n = ids.lock().unwrap().len();
    assert!(n > 1 && n <= 4, "used {n} threads");
}

#[test]
fn completed_counts_finished_jobs() {
    let pool = Pool::new(2);
    assert_eq!(pool.completed(), 0);
    let (tx, rx) = std::sync::mpsc::channel();
    for i in 0..5 {
        let tx = tx.clone();
        pool.execute(move || tx.send(i).unwrap());
    }
    let mut got: Vec<i32> = (0..5).map(|_| rx.recv().unwrap()).collect();
    got.sort_unstable();
    assert_eq!(got, [0, 1, 2, 3, 4]);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(pool.completed(), 5);
}

#[test]
fn pool_can_be_shared_by_reference_across_threads() {
    let pool = Pool::new(2);
    let count = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        for _ in 0..3 {
            let count = Arc::clone(&count);
            let pool = &pool;
            s.spawn(move || {
                for _ in 0..5 {
                    let count = Arc::clone(&count);
                    pool.execute(move || {
                        count.fetch_add(1, Ordering::SeqCst);
                    });
                }
            });
        }
    });
    pool.join();
    assert_eq!(count.load(Ordering::SeqCst), 15);
}

#[test]
#[should_panic(expected = "at least one thread")]
fn zero_threads_panics() {
    let _ = Pool::new(0);
}

#[test]
fn parallel_sums() {
    let data: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum(&data[..5], 16), 15, "more threads than items");
    for threads in [1, 2, 3, 7, 16] {
        assert_eq!(parallel_sum(&data, threads), 500_500, "{threads} threads");
    }
    assert_eq!(parallel_sum(&[], 4), 0);
    let local = vec![u64::from(u32::MAX); 4];
    assert_eq!(parallel_sum(&local, 2), 4 * u64::from(u32::MAX));
}

#[test]
fn counts_words_across_texts() {
    let pool = Pool::new(3);
    let texts = vec![
        "The cat sat".to_string(),
        "the dog  sat\ndown".to_string(),
        String::new(),
        "THE end".to_string(),
    ];
    let counts = word_counts(texts, &pool);
    assert_eq!(counts["the"], 3);
    assert_eq!(counts["sat"], 2);
    assert_eq!(counts["down"], 1);
    assert_eq!(counts.len(), 6);
    assert!(word_counts(Vec::new(), &pool).is_empty());
    pool.join();
}

#[test]
fn pool_is_send() {
    fn send<T: Send>() {}
    send::<Pool>();
}
