// OXIDEBENCH-CANARY-e23560e506b4fb826e32a58b917f3d5f
use edit_cursor::{Buffer, Cursor};

#[test]
fn buffer_basics() {
    let b = Buffer::new("one\ntwo\n");
    assert_eq!(b.line_count(), 3);
    assert_eq!(b.line(2), Some(""));
    assert_eq!(b.line(3), None);
    assert_eq!(b.text(), "one\ntwo\n");
    assert_eq!(Buffer::new("").line_count(), 1);
    let b = Buffer::new("ab\nxyz\nabc\nhé");
    let longest: &str = b.longest_line();
    assert_eq!(longest, "xyz");
}

#[test]
fn inserting_and_moving() {
    let mut b = Buffer::new("hello\nworld");
    {
        let mut c = b.cursor(0, 5);
        c.insert(", dear");
        assert_eq!(c.position(), (0, 11));
        c.right().insert("big ");
        assert_eq!(c.position(), (1, 4));
        assert_eq!(c.current_line(), "big world");
    }
    assert_eq!(b.text(), "hello, dear\nbig world");
    let mut c = b.cursor(9, 99);
    assert_eq!(c.position(), (1, 9), "clamped");
    c.insert("\nend\n!");
    assert_eq!(c.position(), (3, 1));
    drop(c);
    assert_eq!(b.text(), "hello, dear\nbig world\nend\n!");
}

#[test]
fn splitting_mid_line_keeps_the_tail() {
    let mut b = Buffer::new("abcdef");
    b.cursor(0, 3).insert("X\nY");
    assert_eq!(b.text(), "abcX\nYdef");
}

#[test]
fn unicode_columns_are_chars() {
    let mut b = Buffer::new("héllo wörld");
    let mut c = b.cursor(0, 2);
    c.insert("ÿ");
    assert_eq!(c.current_line(), "héÿllo wörld");
    c.right().right().right().right().right();
    assert_eq!(c.position(), (0, 8));
    c.backspace();
    assert_eq!(c.current_line(), "héÿllo örld");
    drop(c);
    assert_eq!(b.line(0), Some("héÿllo örld"));
}

#[test]
fn backspace_and_wrapping() {
    let mut b = Buffer::new("ab\ncd");
    let mut c = b.cursor(1, 0);
    c.left();
    assert_eq!(c.position(), (0, 2));
    c.right();
    assert_eq!(c.position(), (1, 0));
    c.backspace();
    assert_eq!(c.position(), (0, 2));
    assert_eq!(c.current_line(), "abcd");
    c.right().right().right();
    assert_eq!(c.position(), (0, 4), "stops at the end of the last line");
    drop(c);
    let mut c = b.cursor(0, 0);
    c.backspace().left();
    assert_eq!(c.position(), (0, 0), "nothing before the start");
    drop(c);
    assert_eq!(b.text(), "abcd");
}

#[test]
fn word_before_borrows_the_line() {
    let mut b = Buffer::new("let foo_bar1 = baz;");
    let c: Cursor<'_> = b.cursor(0, 12);
    let w: &str = c.word_before();
    assert_eq!(w, "foo_bar1");
    drop(c);
    assert_eq!(b.cursor(0, 3).word_before(), "let");
    assert_eq!(b.cursor(0, 4).word_before(), "");
    assert_eq!(b.cursor(0, 9).word_before(), "foo_b");
    let mut u = Buffer::new("naïve");
    assert_eq!(u.cursor(0, 5).word_before(), "naïve");
}

#[test]
fn undo_by_session() {
    let mut b = Buffer::new("a");
    {
        let mut c = b.cursor(0, 1);
        c.insert("b").insert("c");
    }
    b.cursor(0, 0).right();
    {
        let mut c = b.cursor(0, 3);
        c.insert("\nd");
    }
    assert_eq!(b.text(), "abc\nd");
    for line in b.lines_mut() {
        line.push('!');
    }
    assert_eq!(b.text(), "abc!\nd!");
    assert!(b.undo());
    assert_eq!(b.text(), "abc", "undo restores the text before the session");
    assert!(b.undo());
    assert_eq!(b.text(), "a");
    assert!(!b.undo(), "moving without editing made no undo step");
    let mut c = b.cursor(0, 1);
    c.insert("z").backspace();
    drop(c);
    assert!(
        !b.undo(),
        "a session that ends with the same text makes no step"
    );
}
