// OXIDEBENCH-CANARY-525cd6c26f837bfda10d92daee018c5a
use query_macro::{Param, Query, query};

fn text(s: &str) -> Param {
    Param::Text(s.into())
}

#[test]
fn select_columns() {
    let q = query!(SELECT id, name FROM users);
    assert_eq!(q.sql, "SELECT id, name FROM users");
    assert!(q.params.is_empty());
    assert_eq!(query!(SELECT * FROM logs).sql, "SELECT * FROM logs");
}

#[test]
fn where_with_parameters() {
    let min_age = 18;
    let q: Query = query!(
        SELECT id FROM users WHERE age >= (min_age) AND name != "bob" AND score < 2.5 AND active = true
    );
    assert_eq!(
        q.sql,
        "SELECT id FROM users WHERE age >= ? AND name != ? AND score < ? AND active = ?"
    );
    assert_eq!(
        q.params,
        [
            Param::Int(18),
            text("bob"),
            Param::Float(2.5),
            Param::Bool(true)
        ]
    );
}

#[test]
fn every_operator() {
    let q = query!(
        SELECT a FROM t WHERE a = 1 OR a != 2 OR a < 3 OR a <= 4 OR a > 5 OR a >= 6
            OR a LIKE "x%" OR a NOT LIKE ("y".to_string() + "%")
    );
    assert_eq!(
        q.sql,
        "SELECT a FROM t WHERE a = ? OR a != ? OR a < ? OR a <= ? OR a > ? OR a >= ? OR a LIKE ? OR a NOT LIKE ?"
    );
    assert_eq!(q.params.len(), 8);
    assert_eq!(q.params[7], text("y%"));
}

#[test]
fn column_comparisons_and_nulls() {
    let q =
        query!(SELECT id FROM orders WHERE shipped >= ordered AND note IS NULL AND ref IS NOT NULL);
    assert_eq!(
        q.sql,
        "SELECT id FROM orders WHERE shipped >= ordered AND note IS NULL AND ref IS NOT NULL"
    );
    assert!(q.params.is_empty());
}

#[test]
fn in_lists_groups_and_not() {
    let ids = [3u32, 4];
    let q = query!(
        SELECT name FROM items WHERE (kind = "a" OR kind = "b") AND NOT id IN (1, (ids[0]), (ids[1]),)
    );
    assert_eq!(
        q.sql,
        "SELECT name FROM items WHERE (kind = ? OR kind = ?) AND NOT id IN (?, ?, ?)"
    );
    assert_eq!(
        q.params,
        [
            text("a"),
            text("b"),
            Param::Int(1),
            Param::Int(3),
            Param::Int(4)
        ]
    );
    let q = query!(SELECT x FROM t WHERE ((a = 1 OR b = 2) AND c = 3) OR d IS NULL);
    assert_eq!(
        q.sql,
        "SELECT x FROM t WHERE ((a = ? OR b = ?) AND c = ?) OR d IS NULL"
    );
}

#[test]
fn ordering_and_limits() {
    let page = 25_i64;
    let q = query!(SELECT id, created FROM posts WHERE draft = false ORDER BY created DESC, id LIMIT (page));
    assert_eq!(
        q.sql,
        "SELECT id, created FROM posts WHERE draft = ? ORDER BY created DESC, id LIMIT ?"
    );
    assert_eq!(q.params, [Param::Bool(false), Param::Int(25)]);
    let q = query!(SELECT id FROM posts ORDER BY title ASC LIMIT 10);
    assert_eq!(q.sql, "SELECT id FROM posts ORDER BY title ASC LIMIT 10");
    assert_eq!(
        query!(SELECT id FROM posts LIMIT 1).sql,
        "SELECT id FROM posts LIMIT 1"
    );
}

#[test]
fn delete_statements() {
    let who = String::from("eve");
    let q = query!(DELETE FROM sessions WHERE user = (&who) OR expired = true);
    assert_eq!(q.sql, "DELETE FROM sessions WHERE user = ? OR expired = ?");
    assert_eq!(q.params, [text("eve"), Param::Bool(true)]);
    assert_eq!(query!(DELETE FROM cache).sql, "DELETE FROM cache");
}

#[test]
fn parameters_are_evaluated_once_in_order() {
    let mut calls = Vec::new();
    let mut next = |tag: &'static str| {
        calls.push(tag);
        i64::try_from(calls.len()).unwrap()
    };
    let q = query!(SELECT a FROM t WHERE a = (next("first")) AND b IN ((next("second")), 7) LIMIT (next("third")));
    assert_eq!(
        q.params,
        [Param::Int(1), Param::Int(2), Param::Int(7), Param::Int(3)]
    );
    assert_eq!(calls, ["first", "second", "third"]);
}

mod elsewhere {
    #[test]
    fn works_without_imports() {
        let q = query_macro::query!(SELECT a FROM b WHERE c = 1);
        assert_eq!(q.sql, "SELECT a FROM b WHERE c = ?");
    }
}
