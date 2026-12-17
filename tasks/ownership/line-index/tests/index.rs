// OXIDEBENCH-CANARY-b16829e0e2817299a7a675746257ea98
use line_index::{LineIndex, Section, interleave, longest_common_word, words_of};

const TEXT: &str = "\
# Animals
the quick brown fox
jumps over the lazy dog
# Plants
a fox glove, a fox-tail
oak and ash
";

#[test]
fn words_split_on_non_alphanumerics() {
    let w: Vec<&str> = words_of("fox-tail, a fox glove!").collect();
    assert_eq!(w, ["fox", "tail", "a", "fox", "glove"]);
}

#[test]
fn basic_lookups() {
    let idx = LineIndex::new(TEXT);
    assert_eq!(idx.line(1), Some("the quick brown fox"));
    assert_eq!(idx.line(99), None);
    assert_eq!(
        idx.lines_with("fox"),
        ["the quick brown fox", "a fox glove, a fox-tail"]
    );
    assert_eq!(idx.first_with("the"), Some("the quick brown fox"));
    assert!(idx.lines_with("Fox").is_empty());
    assert_eq!(idx.first_with("cat"), None);
    assert_eq!(idx.longest_line(), Some("jumps over the lazy dog"));
    assert!(idx.words().starts_with(&["Animals", "Plants", "a", "and"]));
}

#[test]
fn results_outlive_the_index() {
    let text = String::from(TEXT);
    let hits = {
        let idx = LineIndex::new(&text);
        idx.lines_with("the")
    };
    let first = LineIndex::new(&text).first_with("oak");
    let line = LineIndex::new(&text).line(0);
    let longest = LineIndex::new(&text).longest_line();
    let words = LineIndex::new(&text).words();
    assert_eq!(hits.len(), 2);
    assert_eq!(first, Some("oak and ash"));
    assert_eq!(line, Some("# Animals"));
    assert_eq!(longest.map(str::len), Some(23));
    assert!(words.contains(&"glove"));
}

#[test]
fn results_point_into_the_text() {
    let text = String::from(TEXT);
    let idx = LineIndex::new(&text);
    let range = text.as_ptr() as usize..text.as_ptr() as usize + text.len();
    for l in idx.lines_with("fox") {
        assert!(range.contains(&(l.as_ptr() as usize)), "no copies");
    }
}

#[test]
fn sections() {
    let s: Section<'_> = {
        let idx = LineIndex::new(TEXT);
        idx.section("Animals").unwrap()
    };
    assert_eq!(s.title, "Animals");
    assert_eq!(s.body, ["the quick brown fox", "jumps over the lazy dog"]);
    let idx = LineIndex::new(TEXT);
    assert_eq!(idx.section("Plants").unwrap().body.len(), 2);
    assert!(idx.section("Rocks").is_none());
}

#[test]
fn common_word_comes_from_the_first_text() {
    let mine = String::from("alpha beta gamma\ndelta epsilon");
    let idx = LineIndex::new(&mine);
    let found = {
        let other = String::from("epsilon, gamma and beta");
        let other_idx = LineIndex::new(&other);
        longest_common_word(&idx, &other_idx)
    };
    assert_eq!(found, Some("epsilon"));
    let p = found.unwrap().as_ptr() as usize;
    assert!((mine.as_ptr() as usize..mine.as_ptr() as usize + mine.len()).contains(&p));
    let tie = longest_common_word(&LineIndex::new("bb aa cc"), &LineIndex::new("cc aa"));
    assert_eq!(tie, Some("aa"));
    assert_eq!(
        longest_common_word(&idx, &LineIndex::new("nothing here")),
        None
    );
}

#[test]
fn interleave_lines() {
    let a = String::from("one\ntwo\nthree");
    let merged = {
        let b = "two\nfour";
        interleave(&a, b)
    };
    assert_eq!(merged, ["one", "two", "four", "three"]);
    assert_eq!(interleave("", ""), Vec::<&str>::new());
    assert_eq!(interleave("x\nx", ""), ["x"]);
}
