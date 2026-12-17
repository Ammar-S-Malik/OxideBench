// OXIDEBENCH-CANARY-5263bb17ae7d2e32d4c48734ef63e02a
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use handler_args::{
    Body, FromRequest, Handler, Number, Query, Rejection, Request, Response, Router,
};

fn req(path: &str, body: &str) -> Request {
    Request {
        path: path.to_string(),
        body: body.to_string(),
        ..Request::default()
    }
}

fn ok(body: &str) -> Response {
    Response {
        status: 200,
        body: body.to_string(),
    }
}

/// A test-only extractor: the `x-user` header as a number.
#[derive(Debug)]
struct UserId(u32);

impl FromRequest for UserId {
    fn from_request(req: &Request) -> Result<Self, Rejection> {
        req.headers
            .iter()
            .find(|(k, _)| k == "x-user")
            .and_then(|(_, v)| v.parse().ok())
            .map(UserId)
            .ok_or(Rejection {
                status: 401,
                message: "who are you?".to_string(),
            })
    }
}

fn hello() -> &'static str {
    "hello"
}

fn echo(Body(b): Body) -> String {
    b
}

fn double(Number(n): Number) -> String {
    (n * 2).to_string()
}

#[test]
fn zero_and_one_argument_functions() {
    let app = Router::new()
        .route("/hello", hello)
        .route("/echo", echo)
        .route("/double", double);
    assert_eq!(app.handle(&req("/hello", "")), ok("hello"));
    assert_eq!(app.handle(&req("/echo", "abc")), ok("abc"));
    assert_eq!(app.handle(&req("/double", " 21 ")), ok("42"));
}

#[test]
fn unknown_path_is_404() {
    let app = Router::new().route("/a", hello);
    assert_eq!(app.handle(&req("/b", "")).status, 404);
}

#[test]
fn rejection_becomes_the_response() {
    let app = Router::new().route("/double", double);
    let r = app.handle(&req("/double", "ten"));
    assert_eq!(r.status, 400);
    assert!(r.body.contains("not a number"));
}

#[test]
fn closures_with_several_arguments() {
    let app = Router::new()
        .route("/two", |Body(b): Body, Query(q): Query| {
            format!("{b}:{}", q.get("k").map_or("-", String::as_str))
        })
        .route(
            "/three",
            |Number(n): Number, user: UserId, Query(q): Query| {
                format!("{} {} {}", n, user.0, q.len())
            },
        )
        .route(
            "/four",
            |a: Body, b: Option<Number>, c: Query, d: Option<UserId>| {
                format!(
                    "{}|{:?}|{}|{:?}",
                    a.0,
                    b.map(|n| n.0),
                    c.0.len(),
                    d.map(|u| u.0)
                )
            },
        );
    let mut r = req("/two", "x");
    r.query.insert("k".to_string(), "v".to_string());
    assert_eq!(app.handle(&r), ok("x:v"));

    let mut r = req("/three", "5");
    r.headers.push(("x-user".to_string(), "7".to_string()));
    assert_eq!(app.handle(&r), ok("5 7 0"));

    assert_eq!(app.handle(&req("/four", "hi")), ok("hi|None|0|None"));
    let mut r = req("/four", "3");
    r.headers.push(("x-user".to_string(), "9".to_string()));
    assert_eq!(app.handle(&r), ok("3|Some(3)|0|Some(9)"));
}

#[test]
fn first_failing_extractor_wins() {
    let app = Router::new()
        .route("/nu", |_n: Number, _u: UserId| "never")
        .route("/un", |_u: UserId, _n: Number| "never");
    let bad = req("/nu", "nope");
    assert_eq!(app.handle(&bad).status, 400);
    let bad = req("/un", "nope");
    let r = app.handle(&bad);
    assert_eq!((r.status, r.body.as_str()), (401, "who are you?"));
}

#[test]
fn many_return_types() {
    let app = Router::new()
        .route("/unit", || ())
        .route("/tuple", || (201, "made"))
        .route("/tuple-owned", |Body(b): Body| (202, b))
        .route(
            "/result",
            |Number(n): Number| -> Result<String, (u16, &'static str)> {
                if n >= 0 {
                    Ok(format!("{n}"))
                } else {
                    Err((422, "negative"))
                }
            },
        )
        .route("/response", || Response {
            status: 418,
            body: "teapot".to_string(),
        });
    assert_eq!(
        app.handle(&req("/unit", "")),
        Response {
            status: 204,
            body: String::new()
        }
    );
    assert_eq!(
        app.handle(&req("/tuple", "")),
        Response {
            status: 201,
            body: "made".to_string()
        }
    );
    assert_eq!(app.handle(&req("/tuple-owned", "q")).status, 202);
    assert_eq!(app.handle(&req("/result", "4")), ok("4"));
    assert_eq!(
        app.handle(&req("/result", "-4")),
        Response {
            status: 422,
            body: "negative".to_string()
        }
    );
    assert_eq!(app.handle(&req("/response", "")).status, 418);
}

#[test]
fn handlers_share_state_and_router_is_thread_safe() {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    let app = Arc::new(Router::new().route("/count", move || {
        counter.fetch_add(1, Ordering::SeqCst);
        "ok"
    }));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let app = Arc::clone(&app);
            thread::spawn(move || {
                for _ in 0..25 {
                    assert_eq!(app.handle(&req("/count", "")).status, 200);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(hits.load(Ordering::SeqCst), 100);
}

#[test]
fn later_route_replaces_earlier() {
    let app = Router::new().route("/x", || "one").route("/x", || "two");
    assert_eq!(app.handle(&req("/x", "")), ok("two"));
}

fn call_directly<H: Handler<Args>, Args>(h: &H, r: &Request) -> Response {
    h.call(r)
}

#[test]
fn handler_trait_is_usable_directly() {
    assert_eq!(call_directly(&echo, &req("/", "direct")), ok("direct"));
    let q = |Query(q): Query| q.into_iter().collect::<HashMap<_, _>>().len().to_string();
    assert_eq!(call_directly(&q, &req("/", "")), ok("0"));
}

#[test]
fn router_is_send_and_sync() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Router>();
}
