// OXIDEBENCH-CANARY-5ecef1b210ae4c77a427965b9972a308
use bank_transfers::{Bank, TransferError};

fn bank() -> Bank {
    let mut b = Bank::new();
    b.open("ana", 100);
    b.open("ben", 50);
    b.open("cy", 75);
    b
}

#[test]
fn transfer_moves_money_and_records_history() {
    let mut b = bank();
    b.transfer(0, 1, 30).unwrap();
    b.transfer(2, 0, 5).unwrap();
    assert_eq!(b.get(0).unwrap().balance, 75);
    assert_eq!(b.get(1).unwrap().balance, 80);
    assert_eq!(b.get(2).unwrap().balance, 70);
    assert_eq!(b.get(0).unwrap().history, vec![-30, 5]);
    assert_eq!(b.get(1).unwrap().history, vec![30]);
    assert_eq!(b.get(2).unwrap().history, vec![-5]);
}

#[test]
fn whole_balance_can_move() {
    let mut b = bank();
    b.transfer(1, 0, 50).unwrap();
    assert_eq!(b.get(1).unwrap().balance, 0);
}

#[test]
fn same_account_is_rejected_first() {
    let mut b = bank();
    assert_eq!(b.transfer(9, 9, 1), Err(TransferError::SameAccount));
    assert_eq!(b.transfer(1, 1, 1), Err(TransferError::SameAccount));
}

#[test]
fn missing_accounts() {
    let mut b = bank();
    assert_eq!(b.transfer(0, 7, 1), Err(TransferError::NoSuchAccount(7)));
    assert_eq!(b.transfer(8, 7, 1), Err(TransferError::NoSuchAccount(8)));
    assert_eq!(b.transfer(8, 0, 1), Err(TransferError::NoSuchAccount(8)));
}

#[test]
fn insufficient_funds_change_nothing() {
    let mut b = bank();
    assert_eq!(
        b.transfer(1, 0, 51),
        Err(TransferError::Insufficient {
            needed: 51,
            available: 50
        })
    );
    assert_eq!(b.get(0).unwrap().balance, 100);
    assert_eq!(b.get(1).unwrap().balance, 50);
    assert!(b.get(0).unwrap().history.is_empty());
    assert!(b.get(1).unwrap().history.is_empty());
}

#[test]
fn overflow_changes_nothing() {
    let mut b = Bank::new();
    b.open("rich", u64::MAX);
    b.open("also rich", u64::MAX - 1);
    assert_eq!(b.transfer(0, 1, 2), Err(TransferError::Overflow));
    assert_eq!(b.get(0).unwrap().balance, u64::MAX);
    assert_eq!(b.get(1).unwrap().balance, u64::MAX - 1);

    let mut b = Bank::new();
    b.open("whale", u64::MAX);
    b.open("empty", 0);
    let too_big = u64::try_from(i64::MAX).unwrap() + 1;
    assert_eq!(b.transfer(0, 1, too_big), Err(TransferError::Overflow));
    assert_eq!(b.get(1).unwrap().balance, 0);
    assert!(b.get(0).unwrap().history.is_empty());
}

#[test]
fn two_richest_can_be_changed_together() {
    let mut b = bank();
    let (first, second) = b.two_richest_mut().unwrap();
    assert_eq!(first.owner, "ana");
    assert_eq!(second.owner, "cy");
    first.balance -= 10;
    second.balance += 10;
    assert_eq!(b.get(0).unwrap().balance, 90);
    assert_eq!(b.get(2).unwrap().balance, 85);
}

#[test]
fn two_richest_ties_go_to_lower_index() {
    let mut b = Bank::new();
    b.open("a", 10);
    b.open("b", 30);
    b.open("c", 30);
    b.open("d", 30);
    let (first, second) = b.two_richest_mut().unwrap();
    assert_eq!((first.owner.as_str(), second.owner.as_str()), ("b", "c"));
}

#[test]
fn two_richest_needs_two_accounts() {
    let mut b = Bank::new();
    assert!(b.two_richest_mut().is_none());
    b.open("solo", 1);
    assert!(b.two_richest_mut().is_none());
}
