// OXIDEBENCH-CANARY-aa825b7b9413467b94950059bb4522c6
use std::io::{self, BufRead, Cursor, Read};

use lending_iterator::{LendingIterator, LineReader, windows_mut};

#[test]
fn windows_see_earlier_changes() {
    let mut v = [1, 2, 3, 4];
    let mut it = windows_mut(&mut v, 2);
    while let Some(w) = it.next() {
        w[1] += w[0];
    }
    assert_eq!(v, [1, 3, 6, 10]);
}

#[test]
fn windows_with_next() {
    let mut v = [0_u8; 5];
    let mut it = windows_mut(&mut v, 3);
    let mut i = 0;
    while let Some(w) = it.next() {
        assert_eq!(w.len(), 3);
        for x in w.iter_mut() {
            *x += 1;
        }
        i += 1;
    }
    assert_eq!(i, 3);
    assert_eq!(v, [1, 2, 3, 2, 1]);
}

#[test]
fn window_counts() {
    let mut v = vec![0; 10];
    assert_eq!(windows_mut(&mut v, 1).count(), 10);
    assert_eq!(windows_mut(&mut v, 10).count(), 1);
    assert_eq!(windows_mut(&mut v, 11).count(), 0);
    let mut empty: [u8; 0] = [];
    assert_eq!(windows_mut(&mut empty, 1).count(), 0);
}

#[test]
#[should_panic(expected = "")]
fn zero_size_panics() {
    let mut v = [1, 2];
    let _ = windows_mut(&mut v, 0);
}

#[test]
fn windows_of_strings() {
    let mut v: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    let mut it = windows_mut(&mut v, 2);
    while let Some(w) = it.next() {
        let first = w[0].clone();
        w[1].insert_str(0, &first);
    }
    assert_eq!(v, ["a", "ab", "abc"]);
}

#[test]
fn lines_without_endings() {
    let input = Cursor::new("one\ntwo\r\n\nlast");
    let mut seen = Vec::new();
    let mut lines = LineReader::new(input);
    while let Some(line) = lines.next() {
        seen.push(line.unwrap().to_owned());
    }
    assert_eq!(seen, ["one", "two", "", "last"]);
}

#[test]
fn line_count_and_empty_input() {
    assert_eq!(LineReader::new(Cursor::new("a\nb\n")).count(), 2);
    assert_eq!(LineReader::new(Cursor::new("")).count(), 0);
}

#[test]
fn lines_reuse_one_buffer() {
    let text = "a fairly long first line to size the buffer\nshort\nmid line\n";
    let mut reader = LineReader::new(Cursor::new(text));
    let first = reader.next().unwrap().unwrap().as_ptr();
    let second = reader.next().unwrap().unwrap().as_ptr();
    let third = reader.next().unwrap().unwrap().as_ptr();
    assert_eq!(first, second, "lines should be lent from the same buffer");
    assert_eq!(second, third, "lines should be lent from the same buffer");
    assert!(reader.next().is_none());
}

struct Failing;

impl Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("disk on fire"))
    }
}

impl BufRead for Failing {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Err(io::Error::other("disk on fire"))
    }
    fn consume(&mut self, _: usize) {}
}

#[test]
fn read_errors_are_lent() {
    let mut reader = LineReader::new(Failing);
    let err = reader.next().unwrap().unwrap_err();
    assert_eq!(err.to_string(), "disk on fire");
}
