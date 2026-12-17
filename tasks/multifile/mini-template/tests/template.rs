// OXIDEBENCH-CANARY-1a168d76fea2beeb03fa4d8b7c2450a7
use mini_template::{Context, Error, Piece, Value, lex, render_str};
use std::collections::BTreeMap;

fn ctx() -> Context {
    let mut user = BTreeMap::new();
    user.insert("name".to_string(), Value::from("Ada"));
    user.insert("admin".to_string(), Value::from(true));
    let mut c = Context::new();
    c.insert("user".into(), Value::Map(user));
    c.insert("items".into(), Value::from(vec!["pen", "ink", "nib"]));
    c.insert("none".into(), Value::List(Vec::new()));
    c.insert("zero".into(), Value::from(0));
    c.insert("item".into(), Value::from("GLOBAL"));
    c.insert("html".into(), Value::from("<b>\"Tom\" & 'Jerry'</b>"));
    c.insert("padded".into(), Value::from("  hi  "));
    c
}

fn r(t: &str) -> Result<String, Error> {
    render_str(t, &ctx())
}

#[test]
fn lexing() {
    assert_eq!(
        lex("a {{ x }}{# note #} b {% if y %}c{ d"),
        Ok(vec![
            Piece::Text("a ".into()),
            Piece::Expr("x".into()),
            Piece::Text(" b ".into()),
            Piece::Tag("if y".into()),
            Piece::Text("c{ d".into()),
        ])
    );
    assert_eq!(lex("ok {{ x"), Err(Error::Unclosed(3)));
    assert_eq!(lex("{# never closed"), Err(Error::Unclosed(0)));
}

#[test]
fn expressions_and_paths() {
    assert_eq!(r("Hi {{ user.name }}!"), Ok("Hi Ada!".into()));
    assert_eq!(r("{{ items }}"), Ok("pen, ink, nib".into()));
    assert_eq!(r("{{zero}}|{{ user.admin }}"), Ok("0|true".into()));
    assert_eq!(
        r("{{ user.email }}"),
        Err(Error::Undefined("user.email".into()))
    );
    assert_eq!(r("{{ missing }}"), Err(Error::Undefined("missing".into())));
    assert_eq!(
        r("tail after tag: {{ zero }} done."),
        Ok("tail after tag: 0 done.".into())
    );
}

#[test]
fn escaping() {
    assert_eq!(
        r("{{ html }}"),
        Ok("&lt;b&gt;&quot;Tom&quot; &amp; &#39;Jerry&#39;&lt;/b&gt;".into())
    );
    assert_eq!(r("{{ html | raw }}"), Ok("<b>\"Tom\" & 'Jerry'</b>".into()));
}

#[test]
fn filters() {
    assert_eq!(
        r("{{ user.name | upper }}{{ user.name | lower }}"),
        Ok("ADAada".into())
    );
    assert_eq!(r("[{{ padded | trim }}]"), Ok("[hi]".into()));
    assert_eq!(
        r("{{ items | len }} {{ user.name | len }}"),
        Ok("3 3".into())
    );
    assert_eq!(
        r("{{ items | join(\" / \") }}"),
        Ok("pen / ink / nib".into())
    );
    assert_eq!(r("{{ missing | default(\"n/a\") }}"), Ok("n/a".into()));
    assert_eq!(
        r("{{ none | default(\"empty\") | upper }}"),
        Ok("EMPTY".into())
    );
    assert_eq!(r("{{ user.name | default(\"x\") }}"), Ok("Ada".into()));
    assert_eq!(
        r("{{ x | shout }}"),
        Err(Error::UnknownFilter("shout".into()))
    );
    assert!(matches!(r("{{ zero | join(\",\") }}"), Err(Error::Type(_))));
}

#[test]
fn conditionals() {
    assert_eq!(
        r("{% if user.admin %}A{% else %}U{% end %}"),
        Ok("A".into())
    );
    assert_eq!(r("{% if not user.admin %}U{% end %}."), Ok(".".into()));
    assert_eq!(
        r("{% if none %}x{% else %}empty{% end %}"),
        Ok("empty".into())
    );
    assert_eq!(r("{% if zero %}x{% else %}0{% end %}"), Ok("0".into()));
    assert_eq!(r("{% if missing %}x{% else %}no{% end %}"), Ok("no".into()));
    assert_eq!(r("{% if not none %}yes{% end %}"), Ok("yes".into()));
}

#[test]
fn loops() {
    assert_eq!(
        r(
            "{% for item in items %}{{ loop.index }}={{ item }}{% if not loop.last %}, {% end %}{% end %}"
        ),
        Ok("1=pen, 2=ink, 3=nib".into())
    );
    assert_eq!(
        r(
            "{% for i in items %}{% if loop.first %}[{% end %}{{ i }}{% if loop.last %}]{% end %}{% end %}"
        ),
        Ok("[peninknib]".into())
    );
    assert_eq!(
        r("{% for i in none %}x{% end %}{{ item }}"),
        Ok("GLOBAL".into())
    );
    assert_eq!(
        r(
            "{% for a in items %}{% for b in items %}{% if loop.first %}{{ a }}{% end %}{% end %}{% end %}"
        ),
        Ok("peninknib".into())
    );
    assert!(matches!(
        r("{% for c in zero %}{% end %}"),
        Err(Error::Type(_))
    ));
}

#[test]
fn structure_errors() {
    assert_eq!(r("{% if zero %}x"), Err(Error::MissingEnd));
    assert_eq!(r("x{% end %}"), Err(Error::Unexpected("end".into())));
    assert_eq!(r("{% else %}"), Err(Error::Unexpected("else".into())));
    assert_eq!(
        r("{% if zero %}a{% else %}b{% else %}c{% end %}"),
        Err(Error::Unexpected("else".into()))
    );
    assert_eq!(r("{% while x %}"), Err(Error::BadTag("while x".into())));
}
