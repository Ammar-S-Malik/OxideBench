// OXIDEBENCH-CANARY-f786e45216967f8a09fcc5444dd2f9fb
use reducer_store::{Reducer, ReducerExt, Store, from_fn};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
enum Action {
    Inc(i64),
    Reset,
    Add(String),
    Done(usize),
}

#[derive(Default)]
struct Counter;

impl Reducer for Counter {
    type State = i64;
    type Action = Action;
    fn reduce(&self, n: &mut i64, a: &Action) {
        match a {
            Action::Inc(d) => *n += d,
            Action::Reset => *n = 0,
            _ => {}
        }
    }
}

#[derive(Debug, Default, PartialEq)]
struct Todos {
    items: Vec<(String, bool)>,
}

enum TodoAction {
    Add(String),
    Done(usize),
}

struct TodoReducer;

impl Reducer for TodoReducer {
    type State = Todos;
    type Action = TodoAction;
    fn reduce(&self, t: &mut Todos, a: &TodoAction) {
        match a {
            TodoAction::Add(s) => t.items.push((s.clone(), false)),
            TodoAction::Done(i) => {
                if let Some(item) = t.items.get_mut(*i) {
                    item.1 = true;
                }
            }
        }
    }
}

fn todo_part(a: &Action) -> Option<TodoAction> {
    match a {
        Action::Add(s) => Some(TodoAction::Add(s.clone())),
        Action::Done(i) => Some(TodoAction::Done(*i)),
        _ => None,
    }
}

#[test]
fn store_basics() {
    let mut s = Store::new(Counter, 10);
    s.dispatch(&Action::Inc(5));
    s.dispatch_all(&[Action::Inc(-3), Action::Add("ignored".into())]);
    assert_eq!(*s.state(), 12);
    assert_eq!(s.dispatched(), 3);
    s.dispatch(&Action::Reset);
    assert_eq!(s.into_state(), 0);
    let d: Store<Counter> = Store::default();
    assert_eq!(*d.state(), 0);
}

#[test]
fn listeners_see_each_new_state() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut s = Store::new(Counter, 0);
    let s2 = Rc::clone(&seen);
    s.subscribe(move |n| s2.borrow_mut().push(*n));
    let count = Rc::new(RefCell::new(0));
    let c2 = Rc::clone(&count);
    s.subscribe(move |_| *c2.borrow_mut() += 1);
    s.dispatch_all(vec![Action::Inc(1), Action::Inc(2), Action::Reset].iter());
    assert_eq!(*seen.borrow(), [1, 3, 0]);
    assert_eq!(*count.borrow(), 3);
}

#[test]
fn closures_and_pointers_are_reducers() {
    let doubler = from_fn(|n: &mut i64, a: &Action| {
        if *a == Action::Inc(0) {
            *n *= 2;
        }
    });
    let mut s = Store::new(&doubler, 3);
    s.dispatch(&Action::Inc(0));
    assert_eq!(*s.state(), 6);
    let boxed: Box<dyn Reducer<State = i64, Action = Action>> = Box::new(Counter);
    let mut s = Store::new(boxed, 1);
    s.dispatch(&Action::Inc(4));
    assert_eq!(*s.state(), 5);
}

#[test]
fn vectors_run_in_order() {
    let rs: Vec<Box<dyn Reducer<State = i64, Action = Action>>> = vec![
        Box::new(Counter),
        Box::new(from_fn(|n: &mut i64, _: &Action| *n *= 10)),
        Box::new(Counter),
    ];
    let mut s = Store::new(rs, 0);
    s.dispatch(&Action::Inc(1));
    assert_eq!(*s.state(), 11);
}

#[test]
fn tuples_split_the_state() {
    let app = (Counter, TodoReducer.on_actions(todo_part));
    let mut s = Store::new(app, (0, Todos::default()));
    s.dispatch_all(&[
        Action::Add("write".into()),
        Action::Inc(2),
        Action::Add("test".into()),
        Action::Done(1),
        Action::Done(9),
    ]);
    assert_eq!(s.state().0, 2);
    assert_eq!(
        s.state().1.items,
        [("write".to_string(), false), ("test".to_string(), true)]
    );
    let three = (
        Counter,
        Counter,
        from_fn(|v: &mut Vec<i64>, a: &Action| {
            if let Action::Inc(d) = a {
                v.push(*d);
            }
        }),
    );
    let mut s = Store::new(three, (0, 100, Vec::new()));
    s.dispatch(&Action::Inc(7));
    s.dispatch(&Action::Reset);
    assert_eq!(s.into_state(), (0, 0, vec![7]));
}

#[test]
fn lenses_focus_on_part_of_a_state() {
    #[derive(Default)]
    struct App {
        clicks: i64,
        todos: Todos,
        name: &'static str,
    }
    let app = (
        Counter.on_state(|a: &mut App| &mut a.clicks),
        TodoReducer
            .on_actions(todo_part)
            .on_state(|a: &mut App| &mut a.todos),
    );
    let mut s = Store::new(
        app,
        (
            App {
                name: "left",
                ..App::default()
            },
            App::default(),
        ),
    );
    s.dispatch_all(&[Action::Inc(3), Action::Add("x".into()), Action::Done(0)]);
    let (left, right) = s.into_state();
    assert_eq!(
        (left.clicks, left.todos.items.len(), left.name),
        (3, 0, "left")
    );
    assert_eq!(
        (right.clicks, right.todos.items),
        (0, vec![("x".to_string(), true)])
    );
}
