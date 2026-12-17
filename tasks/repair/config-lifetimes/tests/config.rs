// OXIDEBENCH-CANARY-a8fab282c39cbd5a4a770857fa2b4519
use config_lifetimes::{Config, Entry, Lines, longer, parse_entry};

const TEXT: &str = "# settings\nname = demo\n\n  port=80  \nbroken line\nname = final\n# end\n";

#[test]
fn lines_skip_blank_and_comments() {
    let lines: Vec<&str> = Lines::new(TEXT).collect();
    assert_eq!(
        lines,
        ["name = demo", "port=80", "broken line", "name = final"]
    );
    assert_eq!(Lines::new("").next(), None);
    assert_eq!(Lines::new("  last  ").collect::<Vec<_>>(), ["last"]);
}

#[test]
fn entries_borrow_from_the_text() {
    let config = Config::new(TEXT);
    let entries: Vec<Entry> = config.entries().collect();
    assert_eq!(
        entries,
        [
            Entry {
                key: "name",
                value: "demo"
            },
            Entry {
                key: "port",
                value: "80"
            },
            Entry {
                key: "name",
                value: "final"
            },
        ]
    );
}

#[test]
fn entry_outlives_the_line_it_came_from() {
    let text = String::from(" a = b = c ");
    let entry = {
        let line = text.trim();
        parse_entry(line).unwrap()
    };
    assert_eq!(
        entry,
        Entry {
            key: "a",
            value: "b = c"
        }
    );
    assert_eq!(parse_entry("no equals"), None);
}

#[test]
fn get_uses_the_last_entry() {
    let config = Config::new(TEXT);
    assert_eq!(config.get("name"), Some("final"));
    assert_eq!(config.get("port"), Some("80"));
    assert_eq!(config.get("missing"), None);
}

#[test]
fn get_or_falls_back() {
    let config = Config::new(TEXT);
    let fallback = String::from("none");
    assert_eq!(config.get_or("port", &fallback), "80");
    assert_eq!(config.get_or("user", &fallback), "none");
    let key = String::from("name");
    let value = config.get(&key);
    drop(key);
    assert_eq!(value, Some("final"));
}

#[test]
fn longer_prefers_a_on_ties() {
    assert_eq!(longer("abc", "de"), "abc");
    assert_eq!(longer("ab", "cde"), "cde");
    assert_eq!(longer("ab", "cd"), "ab");
}
