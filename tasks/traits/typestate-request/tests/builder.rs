// OXIDEBENCH-CANARY-66537c18214e6114a0cb05f5bb79e5f7
use typestate_request::{
    BodyMethod, Builder, Delete, Get, Method, NoMethod, NoUrl, Post, Put, Request, Url,
};

fn is_post<U>(_: &Builder<Post, U>) {}
fn has_url<M>(_: &Builder<M, Url>) {}
fn fresh(_: &Builder<NoMethod, NoUrl>) {}
fn body_ok<M: BodyMethod>() -> &'static str {
    M::NAME
}

#[test]
fn urls() {
    assert_eq!(
        Url::parse("https://example.com:8443/a/b"),
        Ok(Url {
            https: true,
            host: "example.com:8443".into(),
            path: "/a/b".into()
        })
    );
    assert_eq!(Url::parse("http://h").unwrap().path, "/");
    assert!(!Url::parse("http://h/x").unwrap().https);
    assert!(Url::parse("ftp://h").is_err());
    assert!(Url::parse("http:///x").is_err());
    assert!(Url::parse("http://a b/").is_err());
}

#[test]
fn either_order_builds() {
    let b = Builder::new();
    fresh(&b);
    let b = b.post();
    is_post(&b);
    let b = b.url("http://api.test/items").unwrap();
    has_url(&b);
    let r: Request = b.body("{}").build();
    assert_eq!(r.method, "POST");
    assert_eq!(r.body.as_deref(), Some("{}"));

    let r = Builder::new()
        .url("https://h/x")
        .unwrap()
        .header("A", "1")
        .get()
        .build();
    assert_eq!((r.method, r.target.as_str()), ("GET", "/x"));
    assert_eq!(r.headers, [("A".to_string(), "1".to_string())]);
    assert_eq!(
        Builder::new().put().url("http://h").unwrap().build().method,
        "PUT"
    );
    assert_eq!(
        Builder::default()
            .delete()
            .url("http://h")
            .unwrap()
            .build()
            .method,
        "DELETE"
    );
    assert!(Builder::new().get().url("nope").is_err());
}

#[test]
fn queries_and_headers_at_any_stage() {
    let r = Builder::new()
        .query("q", "rust lang")
        .header("Accept", "text/plain")
        .get()
        .query("a&b", "x=y%")
        .url("http://search.test/find")
        .unwrap()
        .header("Accept", "*/*")
        .build();
    assert_eq!(r.target, "/find?q=rust%20lang&a%26b=x%3Dy%25");
    assert_eq!(r.headers.len(), 2);
    assert_eq!(r.headers[1].1, "*/*");
    assert_eq!(r.body, None);
}

#[test]
fn body_replaces_and_only_for_body_methods() {
    let r = Builder::new()
        .put()
        .body("one")
        .url("http://h/p")
        .unwrap()
        .body("two")
        .build();
    assert_eq!(r.body.as_deref(), Some("two"));
    assert_eq!(body_ok::<Post>(), "POST");
    assert_eq!(body_ok::<Put>(), "PUT");
    assert_eq!(<Get as Method>::NAME, "GET");
    assert_eq!(<Delete as Method>::NAME, "DELETE");
}

#[test]
fn wire_format() {
    let r = Builder::new()
        .post()
        .url("http://h:81/submit")
        .unwrap()
        .header("Content-Type", "text/plain")
        .query("n", "1")
        .body("héllo")
        .build();
    assert_eq!(
        r.to_string(),
        "POST /submit?n=1 HTTP/1.1\r\nHost: h:81\r\nContent-Type: text/plain\r\nContent-Length: 6\r\n\r\nhéllo"
    );
    let g = Builder::new().get().url("https://h").unwrap().build();
    assert_eq!(g.to_string(), "GET / HTTP/1.1\r\nHost: h\r\n\r\n");
}
