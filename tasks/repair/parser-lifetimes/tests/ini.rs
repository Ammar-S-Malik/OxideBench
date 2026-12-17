// OXIDEBENCH-CANARY-bdc8d53923a3dca2e62646bfa37a1031
use parser_lifetimes::{Ini, Lines, ParseError, Section, changes, parse, strip_comment};

const TEXT: &str = "\
top = level ; comment
[server]
host = example.com
port=8080
# full-line comment
host = override.example.com

[paths]
root = /srv/www
logs = /var/log/site
";

fn in_text(s: &str, text: &str) -> bool {
    let r = text.as_ptr() as usize..text.as_ptr() as usize + text.len();
    r.contains(&(s.as_ptr() as usize)) || s.is_empty()
}

#[test]
fn lines_and_comments() {
    let lines: Vec<(usize, &str)> = Lines::new("a\r\nb\n\nc").collect();
    assert_eq!(lines, [(1, "a"), (2, "b"), (3, ""), (4, "c")]);
    assert_eq!(Lines::new("").count(), 1);
    assert_eq!(strip_comment("  key = v ; note"), "key = v");
    assert_eq!(strip_comment("# all comment"), "");
    let line = String::from("  x = 1 # y");
    let stripped = strip_comment(&line);
    assert!(in_text(stripped, &line));
}

#[test]
fn parsing() {
    let ini = parse(TEXT).unwrap();
    assert_eq!(
        ini.sections.iter().map(|s| s.name).collect::<Vec<_>>(),
        ["", "server", "paths"]
    );
    assert_eq!(ini.get("", "top"), Some("level"));
    assert_eq!(ini.get("server", "host"), Some("override.example.com"));
    assert_eq!(ini.get("server", "port"), Some("8080"));
    assert_eq!(ini.get("server", "nope"), None);
    assert_eq!(ini.get("nope", "host"), None);
    assert_eq!(
        ini.keys("server").collect::<Vec<_>>(),
        ["host", "port", "host"]
    );
    assert_eq!(ini.longest_value(), Some("override.example.com"));
    let s: &Section<'_> = ini.section("paths").unwrap();
    assert_eq!(s.entries, [("root", "/srv/www"), ("logs", "/var/log/site")]);
    let no_top = parse("[a]\nk=v").unwrap();
    assert_eq!(no_top.sections.len(), 1);
}

#[test]
fn errors() {
    assert_eq!(
        parse("[ok]\nk = v\njunk line\n"),
        Err(ParseError {
            line: 3,
            message: "expected key = value, got \"junk line\"".into()
        })
    );
    assert_eq!(parse("[ ]").unwrap_err().line, 1);
    assert_eq!(parse("\n\n[broken").unwrap_err().line, 3);
}

#[test]
fn results_borrow_the_text_not_the_ini() {
    let text = String::from(TEXT);
    let host = {
        let ini = parse(&text).unwrap();
        ini.get("server", "host").unwrap()
    };
    let keys: Vec<&str> = {
        let ini = parse(&text).unwrap();
        ini.keys("paths").collect()
    };
    let longest = parse(&text).unwrap().longest_value();
    let fallback = {
        let ini = parse(&text).unwrap();
        ini.get_or("paths", "cache", "/tmp")
    };
    let found = {
        let ini = parse(&text).unwrap();
        ini.get_or("paths", "root", "/tmp")
    };
    assert_eq!(host, "override.example.com");
    assert_eq!(keys, ["root", "logs"]);
    assert_eq!(longest, Some("override.example.com"));
    assert_eq!((fallback, found), ("/tmp", "/srv/www"));
    for s in [host, keys[0], found] {
        assert!(in_text(s, &text), "{s} points into the text");
    }
}

#[test]
fn changes_borrow_from_the_newer_text() {
    let old = String::from("[a]\nx = 1\ny = 2\n");
    let base = parse(&old).unwrap();
    let diff = {
        let new = String::from("[a]\nx = 1\ny = 3\n[b]\nz = 4\n");
        let over: Ini<'_> = parse(&new).unwrap();
        let d = changes(&base, &over);
        assert!(
            d.iter()
                .all(|&(s, k, v)| in_text(s, &new) && in_text(k, &new) && in_text(v, &new))
        );
        d.iter()
            .map(|&(s, k, v)| format!("{s}.{k}={v}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(diff, ["a.y=3", "b.z=4"]);
    let new2 = String::from("[a]\nx = 1\n");
    let kept = {
        let over = parse(&new2).unwrap();
        changes(&parse(&old).unwrap(), &over)
    };
    assert!(kept.is_empty());
}
