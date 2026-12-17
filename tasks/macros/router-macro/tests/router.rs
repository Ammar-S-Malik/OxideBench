// OXIDEBENCH-CANARY-7bfc3d3ad192582f43e12448438b9dba
use router_macro::{Params, Seg, match_segments};

fn index(_: &Params) -> String {
    "home".into()
}

fn show_user(p: &Params) -> String {
    format!("user {}", p.get("id").unwrap())
}

fn create_user(_: &Params) -> String {
    "created".into()
}

fn file(p: &Params) -> String {
    format!("file {}", p.get("path").unwrap())
}

mod handlers {
    pub fn status(_: &router_macro::Params) -> String {
        "ok".into()
    }
    pub fn post(p: &router_macro::Params) -> String {
        format!("{}#{}", p.get("user").unwrap(), p.get("n").unwrap())
    }
}

router_macro::router! {
    fn dispatch;
    fn routes;
    GET / => index,
    GET / users / :id => show_user,
    POST / users => create_user,
    GET / users / me => create_user,
    GET / files / *path => file,
    GET / "v1.0" / status => handlers::status,
    DELETE / u / :user / posts / :n => handlers::post
}

mod second {
    router_macro::router! {
        fn go;
        fn list;
        PUT / x => super::index,
    }
}

mod empty {
    router_macro::router! {
        fn go;
        fn list;
    }
}

#[test]
fn matching_segments_directly() {
    let pat = [Seg::Lit("a"), Seg::Param("b"), Seg::Rest("c")];
    let p = match_segments(&pat, "/a/1/x/y/").unwrap();
    assert_eq!(p.get("b"), Some("1"));
    assert_eq!(p.get("c"), Some("x/y"));
    assert_eq!(p.0, [("b", "1".to_string()), ("c", "x/y".to_string())]);
    assert!(
        match_segments(&pat, "/a/1").is_none(),
        "rest needs at least one segment"
    );
    assert!(match_segments(&[Seg::Lit("a")], "/a/b").is_none());
    assert!(match_segments(&[], "/").is_some());
    assert!(match_segments(&[], "/x").is_none());
    assert_eq!(Params::default().get("x"), None);
}

#[test]
fn dispatching() {
    assert_eq!(dispatch("GET", "/"), Some("home".into()));
    assert_eq!(dispatch("GET", ""), Some("home".into()));
    assert_eq!(dispatch("GET", "/users/42"), Some("user 42".into()));
    assert_eq!(
        dispatch("GET", "/users/me"),
        Some("user me".into()),
        "first matching route wins"
    );
    assert_eq!(dispatch("POST", "/users/"), Some("created".into()));
    assert_eq!(dispatch("PUT", "/users"), None);
    assert_eq!(
        dispatch("GET", "/files/a/b/c.txt"),
        Some("file a/b/c.txt".into())
    );
    assert_eq!(dispatch("GET", "/files"), None);
    assert_eq!(dispatch("GET", "/v1.0/status"), Some("ok".into()));
    assert_eq!(dispatch("DELETE", "/u/ann/posts/7"), Some("ann#7".into()));
    assert_eq!(dispatch("get", "/"), None, "methods are case-sensitive");
    assert_eq!(second::go("PUT", "x"), Some("home".into()));
    assert_eq!(empty::go("GET", "/"), None);
}

#[test]
fn listing() {
    assert_eq!(
        routes(),
        [
            "GET /",
            "GET /users/:id",
            "POST /users",
            "GET /users/me",
            "GET /files/*path",
            "GET /v1.0/status",
            "DELETE /u/:user/posts/:n",
        ]
    );
    assert_eq!(second::list(), ["PUT /x"]);
    assert!(empty::list().is_empty());
}
