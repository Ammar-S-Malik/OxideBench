// OXIDEBENCH-CANARY-f9a97d4d3642d61489b86a3e86d96b7a
use url_router::{
    Lookup, Params, Pattern, PatternError, RouteError, Router, Segment, percent_decode, split_path,
};

fn found<'a, T>(l: Lookup<'a, T>) -> (&'a T, Params) {
    match l {
        Lookup::Found { value, params } => (value, params),
        other => panic!("expected a match, got {:?}", std::mem::discriminant(&other)),
    }
}

fn app() -> Router<&'static str> {
    let mut r = Router::new();
    r.add("GET", "/users/:id", "user").unwrap();
    r.add("GET", "/users/me", "me").unwrap();
    r.add("GET", "/users", "list").unwrap();
    r.add("post", "/users", "create").unwrap();
    r.add("DELETE", "/users/:id", "delete").unwrap();
    r.add("GET", "/files/:name", "file").unwrap();
    r.add("GET", "/static/*path", "static").unwrap();
    r.add("GET", "/users/:id/posts/:post", "post").unwrap();
    r
}

#[test]
fn split_path_rules() {
    assert_eq!(split_path("/a/b"), ["a", "b"]);
    assert_eq!(split_path("/a/b/"), ["a", "b"]);
    assert!(split_path("/").is_empty());
    assert!(split_path("").is_empty());
}

#[test]
fn parse_patterns() {
    let p = Pattern::parse("/users/:id/files/*rest").unwrap();
    assert_eq!(
        p.segments,
        [
            Segment::Static("users".into()),
            Segment::Param("id".into()),
            Segment::Static("files".into()),
            Segment::Wildcard("rest".into()),
        ]
    );
    assert_eq!(Pattern::parse("users"), Err(PatternError::MissingSlash));
    assert_eq!(Pattern::parse("/a/:"), Err(PatternError::EmptyName));
    assert_eq!(
        Pattern::parse("/files/*path/edit"),
        Err(PatternError::WildcardNotLast)
    );
    assert_eq!(
        Pattern::parse("/:id/x/:id"),
        Err(PatternError::DuplicateName("id".into()))
    );
}

#[test]
fn static_beats_param_whatever_the_order() {
    let r = app();
    assert_eq!(*found(r.lookup("GET", "/users/me")).0, "me");
    let (v, p) = found(r.lookup("GET", "/users/42"));
    assert_eq!((*v, p.get("id")), ("user", Some("42")));
}

#[test]
fn trailing_slash_is_ignored() {
    let r = app();
    assert_eq!(*found(r.lookup("GET", "/users/")).0, "list");
    assert_eq!(*found(r.lookup("GET", "/users/7/")).0, "user");
}

#[test]
fn methods_ignore_case() {
    let r = app();
    assert_eq!(*found(r.lookup("POST", "/users")).0, "create");
    assert_eq!(*found(r.lookup("get", "/users")).0, "list");
}

#[test]
fn several_params() {
    let r = app();
    let (v, p) = found(r.lookup("GET", "/users/3/posts/hello"));
    assert_eq!(*v, "post");
    assert_eq!(
        (p.get("id"), p.get("post"), p.len()),
        (Some("3"), Some("hello"), 2)
    );
    assert_eq!(p.get("nope"), None);
}

#[test]
fn encoded_slash_stays_in_one_segment() {
    let r = app();
    let (v, p) = found(r.lookup("GET", "/files/a%2Fb"));
    assert_eq!((*v, p.get("name")), ("file", Some("a/b")));
    let (_, p) = found(r.lookup("GET", "/files/report%20(1).pdf"));
    assert_eq!(p.get("name"), Some("report (1).pdf"));
}

#[test]
fn wildcards() {
    let r = app();
    let (v, p) = found(r.lookup("GET", "/static/css/site%2Dmain.css"));
    assert_eq!((*v, p.get("path")), ("static", Some("css/site-main.css")));
    let (_, p) = found(r.lookup("GET", "/static"));
    assert_eq!(p.get("path"), Some(""));
    let (_, p) = found(r.lookup("GET", "/static/"));
    assert_eq!(p.get("path"), Some(""));
}

#[test]
fn not_found_and_method_not_allowed() {
    let r = app();
    assert!(matches!(r.lookup("GET", "/nothing"), Lookup::NotFound));
    assert!(matches!(
        r.lookup("GET", "/users/1/posts"),
        Lookup::NotFound
    ));
    match r.lookup("PUT", "/users/5") {
        Lookup::MethodNotAllowed(m) => assert_eq!(m, ["DELETE", "GET"]),
        _ => panic!("expected 405"),
    }
    match r.lookup("PATCH", "/users/me") {
        Lookup::MethodNotAllowed(m) => assert_eq!(m, ["DELETE", "GET"]),
        _ => panic!("expected 405"),
    }
}

#[test]
fn add_errors() {
    let mut r = app();
    assert_eq!(
        r.add("get", "/users/:id", "again"),
        Err(RouteError::Duplicate {
            method: "GET".into(),
            pattern: "/users/:id".into()
        })
    );
    assert_eq!(
        r.add("GET", "/users/:id/", "again"),
        Err(RouteError::Duplicate {
            method: "GET".into(),
            pattern: "/users/:id/".into()
        })
    );
    assert_eq!(
        r.add("GET", "nope", "x"),
        Err(RouteError::BadPattern(PatternError::MissingSlash))
    );
    assert_eq!(r.patterns().len(), 8);
    assert_eq!(r.patterns()[0], "/users/:id");
}

#[test]
fn percent_decoding() {
    assert_eq!(percent_decode("a%20b"), "a b");
    assert_eq!(percent_decode("%2f%2F"), "//");
    assert_eq!(percent_decode("100%"), "100%");
    assert_eq!(percent_decode("%zz%4"), "%zz%4");
    assert_eq!(percent_decode("caf%C3%A9"), "café");
    assert_eq!(percent_decode("%FF"), "\u{FFFD}");
}
