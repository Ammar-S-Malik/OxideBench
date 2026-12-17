// OXIDEBENCH-CANARY-7c3f66cecabae429ef3fa40939b121d2
use std::sync::Arc;
use type_map::{Plugin, Registry, TypeMap};

#[derive(Debug, Default, PartialEq)]
struct Port(u16);
#[derive(Debug, PartialEq)]
struct Host(String);

#[test]
fn one_value_per_type() {
    let mut m = TypeMap::new();
    assert!(m.is_empty());
    assert_eq!(m.insert(Port(80)), None);
    assert_eq!(m.insert(Host("a".into())), None);
    assert_eq!(m.insert(Port(8080)), Some(Port(80)));
    assert_eq!(m.insert(7u32), None);
    assert_eq!(m.insert(7u64), None, "u32 and u64 are different types");
    assert_eq!(m.len(), 4);
    assert_eq!(m.get::<Port>(), Some(&Port(8080)));
    assert_eq!(m.get::<u32>(), Some(&7));
    assert!(m.get::<i32>().is_none());
    m.get_mut::<Host>().unwrap().0.push('b');
    assert_eq!(m.remove::<Host>(), Some(Host("ab".into())));
    assert!(!m.contains::<Host>());
    assert!(m.contains::<u64>());
    assert_eq!(m.len(), 3);
}

#[test]
fn entries() {
    let mut m = TypeMap::new();
    *m.entry::<u32>().or_insert(1) += 10;
    *m.entry::<u32>().or_insert(100) += 10;
    assert_eq!(m.get::<u32>(), Some(&21));
    m.entry::<Port>().or_default().0 = 22;
    assert_eq!(m.get::<Port>(), Some(&Port(22)));
    let mut called = false;
    m.entry::<Port>().or_insert_with(|| {
        called = true;
        Port(1)
    });
    assert!(!called);
    let v = m
        .entry::<Vec<&'static str>>()
        .and_modify(|v| v.push("no"))
        .or_insert_with(Vec::new);
    v.push("yes");
    m.entry::<Vec<&'static str>>()
        .and_modify(|v| v.push("again"))
        .or_default();
    assert_eq!(m.get::<Vec<&str>>().unwrap(), &["yes", "again"]);
}

#[test]
fn shareable_across_threads() {
    let mut m = TypeMap::new();
    m.insert(Arc::new(5i32));
    let shared = Arc::new(m);
    let s2 = Arc::clone(&shared);
    let got = std::thread::spawn(move || **s2.get::<Arc<i32>>().unwrap())
        .join()
        .unwrap();
    assert_eq!(got, 5);
}

struct Upper;
impl Plugin for Upper {
    fn name(&self) -> &str {
        "upper"
    }
    fn run(&mut self, input: &str) -> String {
        input.to_uppercase()
    }
}

struct Suffix {
    text: String,
    calls: u32,
}
impl Plugin for Suffix {
    fn name(&self) -> &str {
        &self.text
    }
    fn priority(&self) -> i32 {
        5
    }
    fn run(&mut self, input: &str) -> String {
        self.calls += 1;
        format!("{input}{}", self.text)
    }
}

struct Trim;
impl Plugin for Trim {
    fn name(&self) -> &str {
        "trim"
    }
    fn priority(&self) -> i32 {
        -1
    }
    fn run(&mut self, input: &str) -> String {
        input.trim().to_string()
    }
}

#[test]
fn registry_orders_and_runs() {
    let mut r = Registry::new();
    r.register(Suffix {
        text: "!".into(),
        calls: 0,
    });
    r.register(Upper);
    r.register(Trim);
    r.register(Suffix {
        text: "?".into(),
        calls: 0,
    });
    assert_eq!(r.names(), ["trim", "upper", "!", "?"]);
    assert_eq!(r.run_all("  hi "), "HI!?");
    assert_eq!(r.run_all("x"), "X!?");
}

#[test]
fn registry_finds_by_concrete_type() {
    let mut r = Registry::new();
    assert!(r.find::<Upper>().is_none());
    r.register(Upper);
    r.register(Suffix {
        text: "a".into(),
        calls: 0,
    });
    r.register(Suffix {
        text: "b".into(),
        calls: 0,
    });
    assert_eq!(r.find::<Upper>().map(Plugin::name), Some("upper"));
    assert!(r.find::<Trim>().is_none());
    r.run_all("");
    let s = r.find_mut::<Suffix>().unwrap();
    assert_eq!((s.text.as_str(), s.calls), ("a", 1));
    s.text = "c".into();
    assert_eq!(r.run_all("-"), "-cb");
    let taken = r.take_all::<Suffix>();
    assert_eq!(
        taken.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(),
        ["c", "b"]
    );
    assert_eq!(taken[1].calls, 2);
    assert_eq!(r.names(), ["upper"]);
    assert!(r.take_all::<Trim>().is_empty());
}
