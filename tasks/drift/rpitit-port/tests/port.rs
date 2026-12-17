// OXIDEBENCH-CANARY-d6b6d0b18b77e2f65a3a02a017d90993
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use rpitit_port::{MapSource, Source, VecSource, fetch_all, first_match, total_ids};

fn ready<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    match fut.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("future was not ready"),
    }
}

/// A source written the new way, with a borrowed iterator and an async fn.
struct Evens {
    upto: u32,
    label: String,
}

impl Source for Evens {
    fn name(&self) -> String {
        self.label.clone()
    }

    fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.upto).filter(|i| i % 2 == 0)
    }

    async fn fetch(&self, id: u32) -> Option<String> {
        let halved = async { id / 2 }.await;
        if id == 4 {
            None
        } else {
            Some(format!("{}-{halved}", self.label))
        }
    }
}

fn vec_source() -> VecSource {
    VecSource {
        values: vec!["apple".into(), "banana".into(), "cherry".into()],
    }
}

fn map_source() -> MapSource {
    MapSource {
        values: BTreeMap::from([(9, "nine".into()), (2, "two".into()), (5, "five".into())]),
    }
}

#[test]
fn builtin_sources() {
    let v = vec_source();
    assert_eq!(v.name(), "vec(3)");
    assert_eq!(total_ids(&v), 3);
    assert_eq!(ready(v.fetch(1)), Some("banana".into()));
    assert_eq!(ready(v.fetch(7)), None);
    let m = map_source();
    assert_eq!(m.name(), "map(3)");
    assert_eq!(m.ids().collect::<Vec<_>>(), [2, 5, 9]);
}

#[test]
fn helpers_on_builtin_sources() {
    assert_eq!(
        ready(fetch_all(&vec_source())),
        [
            (0, "apple".into()),
            (1, "banana".into()),
            (2, "cherry".into())
        ]
    );
    assert_eq!(ready(first_match(&map_source(), "i")), Some("five".into()));
    assert_eq!(ready(first_match(&vec_source(), "zz")), None);
}

#[test]
fn new_style_implementations() {
    let e = Evens {
        upto: 9,
        label: "ev".into(),
    };
    assert_eq!(total_ids(&e), 5);
    assert_eq!(
        ready(fetch_all(&e)),
        [
            (0, "ev-0".into()),
            (2, "ev-1".into()),
            (6, "ev-3".into()),
            (8, "ev-4".into())
        ]
    );
    assert_eq!(ready(first_match(&e, "-3")), Some("ev-3".into()));
}

#[test]
fn fetch_futures_borrow_the_source() {
    let e = Evens {
        upto: 3,
        label: String::from("x"),
    };
    let fut = e.fetch(2);
    assert_eq!(ready(fut), Some("x-1".into()));
}
