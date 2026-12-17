// OXIDEBENCH-CANARY-1daf601f24c66c72e1cabc826faf7336
use lru_cache::LruCache;

fn keys(c: &LruCache<&'static str, i32>) -> Vec<&'static str> {
    c.iter().map(|(k, _)| *k).collect()
}

#[test]
fn put_get_and_order() {
    let mut c = LruCache::new(3);
    assert!(c.is_empty());
    assert_eq!(c.put("a", 1), None);
    assert_eq!(c.put("b", 2), None);
    assert_eq!(c.put("c", 3), None);
    assert_eq!((c.len(), c.capacity()), (3, 3));
    assert_eq!(keys(&c), ["c", "b", "a"]);
    assert_eq!(c.get(&"a"), Some(&1));
    assert_eq!(keys(&c), ["a", "c", "b"]);
    assert_eq!(c.get(&"zz"), None);
}

#[test]
fn eviction_takes_least_recent() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    c.get(&"a");
    assert_eq!(c.put("c", 3), Some(("b", 2)));
    assert_eq!(keys(&c), ["c", "a"]);
    assert_eq!(c.peek(&"b"), None);
    assert_eq!(c.put("d", 4), Some(("a", 1)));
    assert_eq!(keys(&c), ["d", "c"]);
}

#[test]
fn replacing_returns_old_value_and_touches() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.put("a", 10), Some(("a", 1)));
    assert_eq!(c.len(), 2);
    assert_eq!(keys(&c), ["a", "b"]);
    assert_eq!(c.put("c", 3), Some(("b", 2)));
}

#[test]
fn peek_does_not_touch() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.peek(&"a"), Some(&1));
    assert_eq!(c.put("c", 3), Some(("a", 1)));
}

#[test]
fn get_mut_edits_in_place() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    *c.get_mut(&"a").unwrap() += 5;
    assert_eq!(keys(&c), ["a", "b"]);
    assert_eq!(c.peek(&"a"), Some(&6));
    assert!(c.get_mut(&"x").is_none());
}

#[test]
fn get_or_insert_with_counts() {
    let mut c: LruCache<String, Vec<u32>> = LruCache::new(2);
    let mut made = 0;
    for (word, n) in [("x", 1), ("y", 2), ("x", 3), ("z", 4), ("x", 5)] {
        c.get_or_insert_with(word.to_string(), || {
            made += 1;
            Vec::new()
        })
        .push(n);
    }
    assert_eq!(made, 3, "x is reused while cached");
    assert_eq!(c.peek(&"x".to_string()), Some(&vec![1, 3, 5]));
    assert_eq!(c.peek(&"y".to_string()), None, "y was evicted by z");
    let order: Vec<&str> = c.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(order, ["x", "z"]);
}

#[test]
fn remove_anywhere() {
    let mut c = LruCache::new(5);
    for (i, k) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        c.put(k, i32::try_from(i).unwrap());
    }
    assert_eq!(c.remove(&"c"), Some(2));
    assert_eq!(c.remove(&"e"), Some(4));
    assert_eq!(c.remove(&"a"), Some(0));
    assert_eq!(c.remove(&"a"), None);
    assert_eq!(keys(&c), ["d", "b"]);
    c.put("f", 5);
    c.get(&"b");
    assert_eq!(keys(&c), ["b", "f", "d"]);
    assert_eq!(c.len(), 3);
}

#[test]
fn resize_evicts_oldest_first() {
    let mut c = LruCache::new(4);
    for (i, k) in ["a", "b", "c", "d"].into_iter().enumerate() {
        c.put(k, i32::try_from(i).unwrap());
    }
    c.get(&"a");
    assert_eq!(c.resize(2), [("b", 1), ("c", 2)]);
    assert_eq!(keys(&c), ["a", "d"]);
    assert!(c.resize(10).is_empty());
    c.put("x", 9);
    assert_eq!(c.len(), 3);
}

#[test]
#[should_panic(expected = "capacity")]
fn zero_capacity_panics() {
    let _ = LruCache::<u8, u8>::new(0);
}

#[test]
fn capacity_one() {
    let mut c = LruCache::new(1);
    assert_eq!(c.put("a", 1), None);
    assert_eq!(c.put("b", 2), Some(("a", 1)));
    assert_eq!(c.get(&"b"), Some(&2));
    assert_eq!(c.remove(&"b"), Some(2));
    assert!(c.is_empty());
    assert_eq!(c.iter().count(), 0);
}

#[test]
fn long_random_workload_matches_a_simple_model() {
    let mut c = LruCache::new(8);
    let mut model: Vec<(u32, u32)> = Vec::new(); // most recent first
    let mut x: u32 = 12345;
    for step in 0..5000 {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let key = (x >> 8) % 20;
        match (x >> 4) % 4 {
            0 | 1 => {
                let got = c.put(key, step);
                let expect = if let Some(p) = model.iter().position(|e| e.0 == key) {
                    let old = model.remove(p);
                    Some(old)
                } else if model.len() == 8 {
                    model.pop()
                } else {
                    None
                };
                model.insert(0, (key, step));
                assert_eq!(got, expect);
            }
            2 => {
                let got = c.get(&key).copied();
                let expect = model.iter().position(|e| e.0 == key).map(|p| {
                    let e = model.remove(p);
                    model.insert(0, e);
                    e.1
                });
                assert_eq!(got, expect);
            }
            _ => {
                let got = c.remove(&key);
                let expect = model
                    .iter()
                    .position(|e| e.0 == key)
                    .map(|p| model.remove(p).1);
                assert_eq!(got, expect);
            }
        }
        let order: Vec<(u32, u32)> = c.iter().map(|(k, v)| (*k, *v)).collect();
        assert_eq!(order, model);
    }
}

#[test]
fn borrowed_results_outlive_nothing_they_should_not() {
    let mut c: LruCache<String, String> = LruCache::new(2);
    c.put("k".into(), "v".into());
    let v: &String = c.peek(&"k".to_string()).unwrap();
    let len = v.len();
    let total: usize = c.iter().map(|(k, v)| k.len() + v.len()).sum();
    assert_eq!((len, total), (1, 2));
}
