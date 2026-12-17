// OXIDEBENCH-CANARY-2a8311798099f2eb1863f71332d8c8e9
use std::collections::{BTreeMap, HashMap};

use mini_serde::{
    JsonError, Serialize, SerializeMap, SerializeSeq, Serializer, count_values, to_json,
};

/// A serializer that records the calls made on it, to check that impls use
/// the right methods.
struct Trace;

impl Serializer for Trace {
    type Ok = String;
    type Error = ();
    type Seq = TraceSeq;
    type Map = TraceSeq;
    fn serialize_bool(self, v: bool) -> Result<String, ()> {
        Ok(format!("bool:{v}"))
    }
    fn serialize_i64(self, v: i64) -> Result<String, ()> {
        Ok(format!("i:{v}"))
    }
    fn serialize_u64(self, v: u64) -> Result<String, ()> {
        Ok(format!("u:{v}"))
    }
    fn serialize_f64(self, v: f64) -> Result<String, ()> {
        Ok(format!("f:{v}"))
    }
    fn serialize_str(self, v: &str) -> Result<String, ()> {
        Ok(format!("s:{v}"))
    }
    fn serialize_none(self) -> Result<String, ()> {
        Ok("none".into())
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<TraceSeq, ()> {
        Ok(TraceSeq(format!("seq{len:?}["), Vec::new()))
    }
    fn serialize_map(self, len: Option<usize>) -> Result<TraceSeq, ()> {
        Ok(TraceSeq(format!("map{len:?}{{"), Vec::new()))
    }
}

struct TraceSeq(String, Vec<String>);

impl SerializeSeq for TraceSeq {
    type Ok = String;
    type Error = ();
    fn element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), ()> {
        self.1.push(v.serialize(Trace)?);
        Ok(())
    }
    fn end(self) -> Result<String, ()> {
        Ok(format!("{}{}]", self.0, self.1.join(" ")))
    }
}

impl SerializeMap for TraceSeq {
    type Ok = String;
    type Error = ();
    fn entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        k: &K,
        v: &V,
    ) -> Result<(), ()> {
        self.1
            .push(format!("{}={}", k.serialize(Trace)?, v.serialize(Trace)?));
        Ok(())
    }
    fn end(self) -> Result<String, ()> {
        Ok(format!("{}{}}}", self.0, self.1.join(" ")))
    }
}

fn trace<T: Serialize + ?Sized>(v: &T) -> String {
    v.serialize(Trace).unwrap()
}

struct Point {
    x: i32,
    y: i32,
    label: Option<String>,
}

impl Serialize for Point {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(3))?;
        m.entry("x", &self.x)?;
        m.entry("y", &self.y)?;
        m.entry("label", &self.label)?;
        m.end()
    }
}

#[test]
fn primitives_use_the_right_methods() {
    assert_eq!(trace(&-3i8), "i:-3");
    assert_eq!(trace(&7i64), "i:7");
    assert_eq!(trace(&200u8), "u:200");
    assert_eq!(trace(&9usize), "u:9");
    assert_eq!(trace(&u64::MAX), format!("u:{}", u64::MAX));
    assert_eq!(trace(&1.5f32), "f:1.5");
    assert_eq!(trace(&true), "bool:true");
    assert_eq!(trace("hi"), "s:hi");
    assert_eq!(trace(&String::from("yo")), "s:yo");
    assert_eq!(trace(&'é'), "s:é");
}

#[test]
fn containers() {
    assert_eq!(trace(&Some(3u16)), "u:3");
    assert_eq!(trace(&None::<u16>), "none");
    assert_eq!(trace(&vec![1u32, 2]), "seqSome(2)[u:1 u:2]");
    assert_eq!(trace(&[true; 2]), "seqSome(2)[bool:true bool:true]");
    assert_eq!(trace(&[1i32, 2][..]), "seqSome(2)[i:1 i:2]");
    assert_eq!(
        trace(&(1u8, "a", Some(false))),
        "seqSome(3)[u:1 s:a bool:false]"
    );
    assert_eq!(trace(&(5i16,)), "seqSome(1)[i:5]");
    assert_eq!(trace(&Box::new(4u8)), "u:4");
    assert_eq!(trace(&&&"deep"), "s:deep");
    let b: Box<str> = "boxed".into();
    assert_eq!(trace(&b), "s:boxed");
    let mut m = BTreeMap::new();
    m.insert("b", 2u8);
    m.insert("a", 1u8);
    assert_eq!(trace(&m), "mapSome(2){s:a=u:1 s:b=u:2}");
    let h: HashMap<u32, &str> = [(3, "c"), (1, "a"), (2, "b")].into_iter().collect();
    assert_eq!(trace(&h), "mapSome(3){u:1=s:a u:2=s:b u:3=s:c}");
}

#[test]
fn json_output() {
    assert_eq!(to_json(&vec![1, -2, 3]).unwrap(), "[1,-2,3]");
    assert_eq!(to_json(&Vec::<u8>::new()).unwrap(), "[]");
    assert_eq!(
        to_json(&(true, None::<u8>, 2.5)).unwrap(),
        "[true,null,2.5]"
    );
    assert_eq!(to_json(&1.0f64).unwrap(), "1.0");
    assert_eq!(
        to_json("quote \" slash \\ nl \n tab \t bell \u{7}").unwrap(),
        r#""quote \" slash \\ nl \n tab \t bell \u0007""#
    );
    let p = Point {
        x: 1,
        y: -2,
        label: Some("origin".into()),
    };
    assert_eq!(
        to_json(&vec![p]).unwrap(),
        r#"[{"x":1,"y":-2,"label":"origin"}]"#
    );
    let mut m = BTreeMap::new();
    m.insert(10u32, vec!["a"]);
    m.insert(2u32, vec![]);
    assert_eq!(to_json(&m).unwrap(), r#"{"2":[],"10":["a"]}"#);
}

#[test]
fn json_errors() {
    assert_eq!(to_json(&f64::NAN), Err(JsonError::NonFinite));
    assert_eq!(
        to_json(&vec![1.0, f64::INFINITY]),
        Err(JsonError::NonFinite)
    );
    let mut bad = BTreeMap::new();
    bad.insert(vec![1u8], 1u8);
    assert_eq!(to_json(&bad), Err(JsonError::BadKey));
    let mut bad2 = BTreeMap::new();
    bad2.insert(true, 1u8);
    assert_eq!(to_json(&bad2), Err(JsonError::BadKey));
}

#[test]
fn counting() {
    assert_eq!(count_values(&5u8), 1);
    assert_eq!(count_values(&vec![vec![1, 2], vec![], vec![3]]), 3);
    assert_eq!(count_values(&Vec::<u8>::new()), 0);
    let p = Point {
        x: 0,
        y: 0,
        label: None,
    };
    assert_eq!(count_values(&p), 6);
    assert_eq!(count_values(&(1, "two", [3.0, 4.0])), 4);
}

#[test]
fn generic_code_can_require_serialize() {
    fn both<T: Serialize + ?Sized>(v: &T) -> (String, usize) {
        (to_json(v).unwrap(), count_values(v))
    }
    assert_eq!(both("x"), ("\"x\"".to_string(), 1));
    assert_eq!(both(&[Some(1u8), None]), ("[1,null]".to_string(), 2));
}
