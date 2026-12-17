// OXIDEBENCH-CANARY-9ee396cfe29fe8e310fc1948e51eddfd
use json_macro::{Value, json};

fn obj(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

#[test]
fn literals() {
    assert_eq!(json!(null), Value::Null);
    assert_eq!(json!(true), Value::Bool(true));
    assert_eq!(json!(false), Value::Bool(false));
    assert_eq!(json!(3), Value::Number(3.0));
    assert_eq!(json!(-2.5), Value::Number(-2.5));
    assert_eq!(json!("hi"), Value::String("hi".into()));
}

#[test]
fn empty_containers() {
    assert_eq!(json!([]), Value::Array(vec![]));
    assert_eq!(json!({}), Value::Object(vec![]));
    assert_eq!(json!([[], {}]).to_string(), "[[],{}]");
}

#[test]
fn arrays_with_mixed_items() {
    let v = json!([1, "two", null, true, [3, [4]], { "five": 5 }]);
    assert_eq!(v.to_string(), r#"[1,"two",null,true,[3,[4]],{"five":5}]"#);
}

#[test]
fn trailing_commas() {
    assert_eq!(json!([1, 2,]), json!([1, 2]));
    assert_eq!(json!({ "a": 1, }), json!({ "a": 1 }));
    assert_eq!(json!([{ "a": [null,], },]).to_string(), r#"[{"a":[null]}]"#);
}

#[test]
fn objects_keep_order() {
    let v = json!({ "z": 1, "a": 2, "m": { "y": null, "b": false } });
    assert_eq!(
        v,
        obj(vec![
            ("z", Value::Number(1.0)),
            ("a", Value::Number(2.0)),
            (
                "m",
                obj(vec![("y", Value::Null), ("b", Value::Bool(false))])
            ),
        ])
    );
}

#[test]
fn multi_token_expressions() {
    let name = String::from("ana");
    let ages = vec![30, 31];
    let v = json!({
        "name": name.clone(),
        "len": name.len(),
        "next": 30 + 1,
        "neg": -2,
        "ages": ages.clone(),
        "first": ages[0] * 2,
        "maybe": Some("x"),
        "none": None::<i32>,
    });
    assert_eq!(
        v.to_string(),
        r#"{"name":"ana","len":3,"next":31,"neg":-2,"ages":[30,31],"first":60,"maybe":"x","none":null}"#
    );
}

#[test]
fn expressions_with_inner_commas() {
    let pick = |a: i32, b: i32| a.max(b);
    let v = json!([pick(1, 7), (1, 2).1, [1, 2].len(), { "k": pick(3, 2) }]);
    assert_eq!(v.to_string(), r#"[7,2,2,{"k":3}]"#);
}

#[test]
fn deep_nesting() {
    let v = json!({
        "a": { "b": { "c": [ [ [ { "d": [true, { "e": null }] } ] ] ] } }
    });
    assert_eq!(
        v.to_string(),
        r#"{"a":{"b":{"c":[[[{"d":[true,{"e":null}]}]]]}}}"#
    );
}

#[test]
fn variables_named_like_keywords() {
    let null_count = 4;
    let truth = true;
    assert_eq!(json!([null_count, truth]).to_string(), "[4,true]");
}
