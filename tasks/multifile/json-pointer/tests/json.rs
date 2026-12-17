// OXIDEBENCH-CANARY-ffd48f8cacbe693eeca044634f06b037
use json_pointer::{Op, PatchError, Pointer, PointerError, Value, apply_patch, parse};

fn j(text: &str) -> Value {
    parse(text).unwrap()
}

#[test]
fn parse_and_print() {
    let v = j(r#" { "a" : [1, 2.5, -3e2, true, null], "b": {"c": "d"} } "#);
    assert_eq!(
        v.to_string(),
        r#"{"a":[1,2.5,-300,true,null],"b":{"c":"d"}}"#
    );
    assert_eq!(j("1e-3"), Value::Number(0.001));
    assert_eq!(j("-0.5E+1"), Value::Number(-5.0));
    assert_eq!(j("[]"), Value::Array(vec![]));
    assert_eq!(j(r#"{"k":1,"k":2}"#).to_string(), r#"{"k":2}"#);
}

#[test]
fn strings_and_escapes() {
    let v = j(r#""q\" s\\ sl\/ nl\n tab\t u\u00e9 pair\ud83d\ude00""#);
    assert_eq!(
        v,
        Value::String("q\" s\\ sl/ nl\n tab\t u\u{e9} pair\u{1F600}".into())
    );
    assert_eq!(
        Value::String("say \"hi\"\n\\ \u{1}".into()).to_string(),
        r#""say \"hi\"\n\\ \u0001""#
    );
    assert_eq!(
        Value::Object(vec![("a\"b".into(), Value::Null)]).to_string(),
        r#"{"a\"b":null}"#
    );
}

#[test]
fn parse_errors() {
    for (text, at) in [
        ("", 0),
        ("[1,]", 3),
        ("01", 0),
        ("1.", 2),
        ("1e", 2),
        ("tru", 0),
        (r#""\x""#, 2),
        ("[1] x", 4),
        ("{\"a\" 1}", 5),
        ("\"unterminated", 13),
    ] {
        assert_eq!(parse(text).map_err(|e| e.at), Err(at), "{text:?}");
    }
}

#[test]
fn pointers() {
    let doc = j(r#"{"a/b": 1, "m~n": 2, "~1": 3, "": 4, "arr": [10, [20, 30]]}"#);
    let get = |p: &str| Pointer::parse(p).and_then(|p| p.get(&doc).cloned());
    assert_eq!(get("").unwrap(), doc);
    assert_eq!(get("/a~1b"), Ok(Value::Number(1.0)));
    assert_eq!(get("/m~0n"), Ok(Value::Number(2.0)));
    assert_eq!(get("/~01"), Ok(Value::Number(3.0)), "~01 is the key ~1");
    assert_eq!(get("/"), Ok(Value::Number(4.0)));
    assert_eq!(get("/arr/1/0"), Ok(Value::Number(20.0)));
    assert_eq!(get("/arr/2"), Err(PointerError::NotFound));
    assert_eq!(get("/arr/01"), Err(PointerError::BadIndex("01".into())));
    assert_eq!(get("/arr/-1"), Err(PointerError::BadIndex("-1".into())));
    assert_eq!(get("/nope"), Err(PointerError::NotFound));
    assert_eq!(get("a"), Err(PointerError::Syntax));
    assert_eq!(get("/a~2"), Err(PointerError::Syntax));
    let p = Pointer::parse("/a~1b/~0/0").unwrap();
    assert_eq!(p.tokens(), ["a/b", "~", "0"]);
    assert_eq!(p.to_string(), "/a~1b/~0/0");
}

#[test]
fn patching() {
    let mut doc = j(r#"{"list": [1, 2], "obj": {"x": 1}}"#);
    apply_patch(
        &mut doc,
        &[
            Op::Add {
                path: "/list/-".into(),
                value: Value::Number(3.0),
            },
            Op::Add {
                path: "/list/0".into(),
                value: Value::Number(0.0),
            },
            Op::Replace {
                path: "/obj/x".into(),
                value: Value::Bool(true),
            },
            Op::Copy {
                from: "/list".into(),
                path: "/copy".into(),
            },
            Op::Move {
                from: "/obj/x".into(),
                path: "/moved".into(),
            },
            Op::Remove {
                path: "/list/1".into(),
            },
            Op::Test {
                path: "/copy/3".into(),
                value: Value::Number(3.0),
            },
        ],
    )
    .unwrap();
    assert_eq!(
        doc.to_string(),
        r#"{"list":[0,2,3],"obj":{},"copy":[0,1,2,3],"moved":true}"#
    );
}

#[test]
fn failed_patches_change_nothing() {
    let original = j(r#"{"a": {"b": [1]}}"#);
    let mut doc = original.clone();
    let r = apply_patch(
        &mut doc,
        &[
            Op::Add {
                path: "/c".into(),
                value: Value::Null,
            },
            Op::Test {
                path: "/a/b/0".into(),
                value: Value::Number(2.0),
            },
        ],
    );
    assert_eq!(r, Err(PatchError::TestFailed { op: 1 }));
    assert_eq!(doc, original);
    let r = apply_patch(
        &mut doc,
        &[Op::Move {
            from: "/a".into(),
            path: "/a/b/0".into(),
        }],
    );
    assert_eq!(r, Err(PatchError::MoveIntoChild { op: 0 }));
    let r = apply_patch(
        &mut doc,
        &[Op::Add {
            path: "/a/b/5".into(),
            value: Value::Null,
        }],
    );
    assert_eq!(
        r,
        Err(PatchError::Pointer {
            op: 0,
            error: PointerError::NotFound
        })
    );
    assert_eq!(doc, original);
    apply_patch(
        &mut doc,
        &[Op::Move {
            from: "/a/b".into(),
            path: "/a/b".into(),
        }],
    )
    .unwrap();
    assert_eq!(doc, original);
}
