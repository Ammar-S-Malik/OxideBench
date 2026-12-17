// OXIDEBENCH-CANARY-e6979604a0bbd797856a3e4db3b9cf64
use html_macro::{html, push_escaped};

#[test]
fn elements_and_text() {
    assert_eq!(html!(p { "hi" }), "<p>hi</p>");
    assert_eq!(html!(), "");
    assert_eq!(html!("just text"), "just text");
    assert_eq!(
        html!(div { h1 { "Title" } p { "a" "b" } }),
        "<div><h1>Title</h1><p>ab</p></div>"
    );
    assert_eq!(html!(br; hr; p {}), "<br><hr><p></p>");
    assert_eq!(html!(span { 42 " items" }), "<span>42 items</span>");
}

#[test]
fn escaping() {
    assert_eq!(
        html!(p { "a < b && c > \"d\" 'e'" }),
        "<p>a &lt; b &amp;&amp; c &gt; &quot;d&quot; &#39;e&#39;</p>"
    );
    let user = "<script>alert(1)</script>";
    assert_eq!(
        html!(b { (user) }),
        "<b>&lt;script&gt;alert(1)&lt;/script&gt;</b>"
    );
    assert_eq!(html!(div { @raw("<i>ok</i>") }), "<div><i>ok</i></div>");
    let mut s = String::from("x");
    push_escaped(&mut s, 3.5);
    push_escaped(&mut s, "&");
    assert_eq!(s, "x3.5&amp;");
}

#[test]
fn attributes() {
    let id = "main";
    let n = 3;
    assert_eq!(
        html!(div(class = "card", id = id) { "x" }),
        r#"<div class="card" id="main">x</div>"#
    );
    assert_eq!(
        html!(input(value = format!("{n} > 2"), size = n,);),
        r#"<input value="3 &gt; 2" size="3">"#
    );
    assert_eq!(html!(a() { "empty attrs" }), "<a>empty attrs</a>");
}

#[test]
fn expressions() {
    let name = String::from("Ada");
    let items = vec!["one", "two"];
    assert_eq!(
        html!(p { "Hello, " (name) "! You have " (items.len()) " items." }),
        "<p>Hello, Ada! You have 2 items.</p>"
    );
    assert_eq!(
        html!(p { (if items.is_empty() { "none" } else { "some" }) }),
        "<p>some</p>"
    );
}

#[test]
fn loops_and_conditionals() {
    let items = vec![("a", 1), ("b&c", 2)];
    assert_eq!(
        html!(ul { @for (name, n) in (&items) { li(data = n) { (name) } } }),
        r#"<ul><li data="1">a</li><li data="2">b&amp;c</li></ul>"#
    );
    for logged_in in [true, false] {
        let out = html!(
            nav {
                @if (logged_in) { a(href = "/out") { "Log out" } } @else { a(href = "/in") { "Log in" } }
                @if (!logged_in) { br; }
            }
        );
        if logged_in {
            assert_eq!(out, r#"<nav><a href="/out">Log out</a></nav>"#);
        } else {
            assert_eq!(out, r#"<nav><a href="/in">Log in</a><br></nav>"#);
        }
    }
    let empty: Vec<u8> = vec![];
    assert_eq!(html!(ol { @for x in (empty) { li { (x) } } }), "<ol></ol>");
}

#[test]
fn nested_macro_calls_and_hygiene() {
    let out = 5;
    let inner = html!(i { (out) });
    assert_eq!(html!(p { @raw(inner) " " (out) }), "<p><i>5</i> 5</p>");
}

#[test]
fn page() {
    let rows = [("Rust", 2015), ("Go", 2012)];
    let page = html!(
        html {
            head { title { "Langs" } }
            body(class = "dark") {
                table {
                    @for (lang, year) in (rows) {
                        tr { td { (lang) } td { (year) } }
                    }
                }
            }
        }
    );
    assert_eq!(
        page,
        concat!(
            "<html><head><title>Langs</title></head>",
            r#"<body class="dark"><table>"#,
            "<tr><td>Rust</td><td>2015</td></tr>",
            "<tr><td>Go</td><td>2012</td></tr>",
            "</table></body></html>"
        )
    );
}
