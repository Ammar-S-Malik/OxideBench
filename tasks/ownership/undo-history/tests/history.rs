// OXIDEBENCH-CANARY-a7b31c74a9d9aaacccad0b2c2fff80de
use undo_history::{Command, History};

/// Text edits. Deliberately not `Clone`: commands must be moved around.
#[derive(Debug, PartialEq)]
enum Edit {
    Insert { at: usize, text: String },
    Delete { at: usize, len: usize },
}

impl Command<String> for Edit {
    fn apply(self, s: &mut String) -> Edit {
        match self {
            Edit::Insert { at, text } => {
                let len = text.len();
                s.insert_str(at, &text);
                Edit::Delete { at, len }
            }
            Edit::Delete { at, len } => {
                let text: String = s.drain(at..at + len).collect();
                Edit::Insert { at, text }
            }
        }
    }
}

fn ins(at: usize, text: &str) -> Edit {
    Edit::Insert {
        at,
        text: text.into(),
    }
}

fn del(at: usize, len: usize) -> Edit {
    Edit::Delete { at, len }
}

#[test]
fn run_undo_redo() {
    let mut h = History::new(String::new(), 10);
    assert!(!h.can_undo() && !h.can_redo());
    h.run(ins(0, "hello"));
    h.run(ins(5, " world"));
    h.run(del(0, 1));
    assert_eq!(h.state(), "ello world");
    assert!(h.undo());
    assert_eq!(h.state(), "hello world");
    assert!(h.undo());
    assert_eq!(h.state(), "hello");
    assert!(h.can_redo());
    assert!(h.redo());
    assert_eq!(h.state(), "hello world");
    assert!(h.undo() && h.undo());
    assert_eq!(h.state(), "");
    assert!(!h.undo());
    assert!(h.redo() && h.redo() && h.redo());
    assert_eq!(h.state(), "ello world");
    assert!(!h.redo());
}

#[test]
fn new_commands_clear_redo() {
    let mut h = History::new(String::from("ab"), 10);
    h.run(ins(2, "c"));
    h.undo();
    h.run(ins(0, "x"));
    assert!(!h.can_redo());
    assert!(!h.redo());
    assert_eq!(h.into_state(), "xab");
}

#[test]
fn transactions_are_one_step() {
    let mut h = History::new(String::from("title"), 10);
    let r: Result<usize, ()> = h.transaction(|tx| {
        tx.run(ins(0, "<"));
        let end = tx.state().len();
        tx.run(ins(end, ">"));
        tx.run(del(1, 1));
        Ok(tx.state().len())
    });
    assert_eq!(r, Ok(6));
    assert_eq!(h.state(), "<itle>");
    h.undo();
    assert_eq!(h.state(), "title", "all three edits undone together");
    h.redo();
    assert_eq!(h.state(), "<itle>", "and redone in order");
    h.undo();
    h.redo();
    assert_eq!(h.state(), "<itle>");
}

#[test]
fn failed_transactions_roll_back() {
    let mut h = History::new(String::from("abc"), 10);
    h.run(ins(3, "d"));
    h.undo();
    let r: Result<(), String> = h.transaction(|tx| {
        tx.run(del(0, 1));
        tx.run(ins(0, "XY"));
        assert_eq!(tx.state(), "XYbc");
        Err("nope".into())
    });
    assert_eq!(r, Err("nope".to_string()));
    assert_eq!(h.state(), "abc");
    assert!(!h.can_undo(), "nothing recorded");
    assert!(h.can_redo(), "a failed transaction keeps the redo stack");
    let empty: Result<(), ()> = h.transaction(|_| Ok(()));
    assert!(empty.is_ok());
    assert!(!h.can_undo(), "empty transactions record nothing");
    assert!(h.can_redo());
}

#[test]
fn limit_forgets_oldest_steps() {
    let mut h = History::new(String::new(), 2);
    for c in ["a", "b", "c", "d"] {
        let at = h.state().len();
        h.run(ins(at, c));
    }
    assert!(h.undo() && h.undo());
    assert!(!h.undo());
    assert_eq!(h.state(), "ab");
    assert!(h.redo() && h.redo());
    assert_eq!(h.state(), "abcd");
}

#[test]
#[should_panic(expected = "limit")]
fn zero_limit_panics() {
    let _ = History::<String, Edit>::new(String::new(), 0);
}

/// A command over a different kind of state, holding a boxed closure.
struct Swap(Box<dyn FnOnce(&mut Vec<i32>) -> Box<dyn FnOnce(&mut Vec<i32>)>>);

struct Undoer(Box<dyn FnOnce(&mut Vec<i32>)>);

enum VecCmd {
    Do(Swap),
    Undo(Undoer),
    Push(i32),
    Pop,
}

impl Command<Vec<i32>> for VecCmd {
    fn apply(self, v: &mut Vec<i32>) -> VecCmd {
        match self {
            VecCmd::Do(Swap(f)) => VecCmd::Undo(Undoer(f(v))),
            VecCmd::Undo(Undoer(f)) => {
                f(v);
                VecCmd::Pop
            }
            VecCmd::Push(x) => {
                v.push(x);
                VecCmd::Pop
            }
            VecCmd::Pop => VecCmd::Push(v.pop().expect("something to pop")),
        }
    }
}

#[test]
fn works_with_any_state_and_command() {
    let mut h = History::new(vec![1], 5);
    h.run(VecCmd::Push(2));
    h.run(VecCmd::Do(Swap(Box::new(|v| {
        v.push(99);
        Box::new(|v| {
            v.pop();
        })
    }))));
    assert_eq!(h.state(), &[1, 2, 99]);
    h.undo();
    assert_eq!(h.state(), &[1, 2]);
    h.undo();
    assert_eq!(h.state(), &[1]);
    h.redo();
    assert_eq!(h.state(), &[1, 2]);
}
