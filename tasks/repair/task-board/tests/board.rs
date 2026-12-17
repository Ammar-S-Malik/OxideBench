// OXIDEBENCH-CANARY-0551e9675eaa4c7fa023c8f72f71aef3
use task_board::{Board, Task};

fn board() -> Board {
    let mut b = Board::new();
    b.add("write tests", &["dev", "qa"]);
    b.add("ship", &["ops"]);
    b.add("celebrate", &[]);
    b
}

#[test]
fn add_assigns_ids_and_logs() {
    let mut b = board();
    assert_eq!(b.add("again", &["dev"]), 4);
    assert_eq!(b.tasks().len(), 4);
    assert_eq!(
        b.tasks()[0],
        Task {
            id: 1,
            title: "write tests".into(),
            tags: vec!["dev".into(), "qa".into()],
            done: false,
        }
    );
    assert_eq!(
        b.log(),
        [
            "added 1: write tests",
            "added 2: ship",
            "added 3: celebrate",
            "added 4: again"
        ]
    );
}

#[test]
fn complete_once() {
    let mut b = board();
    assert!(b.complete(2));
    assert!(!b.complete(2));
    assert!(!b.complete(9));
    assert!(b.tasks()[1].done);
    assert_eq!(b.log().last().unwrap(), "done 2");
    assert_eq!(b.log().len(), 4);
}

#[test]
fn retag_counts_tasks() {
    let mut b = board();
    b.add("review", &["dev", "dev"]);
    assert_eq!(b.retag("dev", "eng"), 2);
    assert_eq!(b.tasks()[3].tags, ["eng", "eng"]);
    assert_eq!(b.retag("nope", "x"), 0);
    assert_eq!(&b.log()[4..], ["retagged 1", "retagged 4"]);
}

#[test]
fn take_done_keeps_order() {
    let mut b = board();
    b.add("four", &[]);
    b.complete(3);
    b.complete(1);
    let done = b.take_done();
    assert_eq!(done.iter().map(|t| t.id).collect::<Vec<_>>(), [1, 3]);
    assert_eq!(b.tasks().iter().map(|t| t.id).collect::<Vec<_>>(), [2, 4]);
    assert!(b.take_done().is_empty());
    assert_eq!(b.add("five", &[]), 5);
}

#[test]
fn tags_sorted_and_unique() {
    let mut b = board();
    b.add("more", &["qa", "alpha"]);
    assert_eq!(b.all_tags(), ["alpha", "dev", "ops", "qa"]);
    assert!(Board::new().all_tags().is_empty());
}
