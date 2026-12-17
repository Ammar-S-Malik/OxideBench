// OXIDEBENCH-CANARY-e415bd86851d37ccf06884d70dda0f54
use spsc_queue::channel;
use std::rc::Rc;
use std::thread;

#[test]
fn fifo_and_full() {
    let (mut p, mut c) = channel(3);
    assert_eq!(p.capacity(), 3);
    assert!(p.is_empty() && c.is_empty());
    assert_eq!(p.push(1), Ok(()));
    assert_eq!(p.push(2), Ok(()));
    assert_eq!(p.push(3), Ok(()));
    assert_eq!(p.push(4), Err(4));
    assert_eq!((p.len(), c.len()), (3, 3));
    assert_eq!(c.peek(), Some(&1));
    assert_eq!(c.pop(), Some(1));
    assert_eq!(p.push(4), Ok(()));
    assert_eq!(c.by_ref().collect::<Vec<_>>(), [2, 3, 4]);
    assert_eq!(c.pop(), None);
    assert_eq!(c.peek(), None);
}

#[test]
fn wraps_around_many_times() {
    let (mut p, mut c) = channel(2);
    for i in 0..50u32 {
        p.push(i).unwrap();
        if i % 2 == 1 {
            assert_eq!(c.pop(), Some(i - 1));
            assert_eq!(c.pop(), Some(i));
        }
    }
    assert!(c.is_empty());
}

#[test]
#[should_panic(expected = "capacity")]
fn zero_capacity_panics() {
    let _ = channel::<u8>(0);
}

#[test]
fn leftover_items_are_dropped_once() {
    let token = Rc::new(());
    {
        let (mut p, mut c) = channel(4);
        for _ in 0..4 {
            p.push(Rc::clone(&token)).unwrap();
        }
        drop(c.pop());
        assert_eq!(Rc::strong_count(&token), 4);
        drop(p);
        assert!(c.is_abandoned());
        assert_eq!(Rc::strong_count(&token), 4, "items wait for the consumer");
        assert!(c.pop().is_some());
    }
    assert_eq!(Rc::strong_count(&token), 1);
    let (mut p, c) = channel(2);
    p.push(Rc::clone(&token)).unwrap();
    drop(c);
    assert!(p.is_abandoned());
    assert_eq!(p.push(Rc::clone(&token)), Ok(()));
    drop(p);
    assert_eq!(Rc::strong_count(&token), 1);
}

#[test]
fn strings_and_zero_sized_items() {
    let (mut p, mut c) = channel(3);
    p.push(String::from("hello")).unwrap();
    p.push(String::from("world")).unwrap();
    assert_eq!(c.peek().map(String::as_str), Some("hello"));
    assert_eq!(c.pop().as_deref(), Some("hello"));
    drop(c);
    let (mut p, mut c) = channel(2);
    assert_eq!(p.push(()), Ok(()));
    assert_eq!(p.push(()), Ok(()));
    assert_eq!(p.push(()), Err(()));
    assert_eq!(c.pop(), Some(()));
    assert_eq!(c.len(), 1);
}

#[test]
fn across_threads() {
    let (mut p, mut c) = channel::<Box<u64>>(4);
    let n: u64 = if cfg!(miri) { 60 } else { 20_000 };
    let producer = thread::spawn(move || {
        for i in 0..n {
            let mut item = Box::new(i);
            loop {
                match p.push(item) {
                    Ok(()) => break,
                    Err(back) => {
                        item = back;
                        thread::yield_now();
                    }
                }
            }
        }
    });
    let consumer = thread::spawn(move || {
        let mut expected = 0;
        while expected < n {
            match c.pop() {
                Some(v) => {
                    assert_eq!(*v, expected);
                    expected += 1;
                }
                None => thread::yield_now(),
            }
        }
        assert!(c.pop().is_none());
    });
    producer.join().unwrap();
    consumer.join().unwrap();
}

fn assert_send<T: Send>() {}

#[test]
fn halves_are_send() {
    assert_send::<spsc_queue::Producer<String>>();
    assert_send::<spsc_queue::Consumer<Vec<u8>>>();
}
