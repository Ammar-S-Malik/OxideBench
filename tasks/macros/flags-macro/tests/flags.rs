// OXIDEBENCH-CANARY-fdd720cb71ad4730a5af996d8bfda3d7
use std::collections::HashSet;

flags_macro::flags! {
    /// File permissions.
    #[derive(PartialOrd, Ord)]
    pub struct Perms: u8 {
        /// May read.
        READ = 0b001,
        WRITE = 0b010,
        EXEC = 0b100,
    }
}

mod inner {
    flags_macro::flags! {
        pub(crate) struct Wide: u16 {
            LOW = 1,
            HIGH = 1 << 15
        }
    }
}

flags_macro::flags! {
    struct Single: u32 { ONLY = 0x10 }
}

use inner::Wide;

const ALL_BITS: u8 = Perms::all().bits();
const RW: Perms = Perms::from_bits_truncate(0b011);

#[test]
fn constants_and_bits() {
    assert_eq!(Perms::READ.bits(), 1);
    assert_eq!(Perms::EXEC.bits(), 4);
    assert_eq!(ALL_BITS, 0b111);
    assert_eq!(Perms::empty().bits(), 0);
    assert_eq!(Perms::default(), Perms::empty());
    assert_eq!(Wide::all().bits(), 0x8001);
    assert_eq!(Single::ONLY.bits(), 0x10);
}

#[test]
fn from_bits_checks_undefined_bits() {
    assert_eq!(Perms::from_bits(0b101), Some(Perms::READ | Perms::EXEC));
    assert_eq!(Perms::from_bits(0b1000), None);
    assert_eq!(Perms::from_bits_truncate(0b1111_1010), Perms::WRITE);
    assert_eq!(Wide::from_bits(2), None);
    assert_eq!(RW, Perms::READ | Perms::WRITE);
}

#[test]
fn queries() {
    let rw = Perms::READ | Perms::WRITE;
    assert!(rw.contains(Perms::READ));
    assert!(rw.contains(rw));
    assert!(!rw.contains(Perms::all()));
    assert!(rw.contains(Perms::empty()));
    assert!(rw.intersects(Perms::WRITE | Perms::EXEC));
    assert!(!rw.intersects(Perms::EXEC));
    assert!(Perms::empty().is_empty());
    assert!(!rw.is_empty());
}

#[test]
fn operators() {
    let r = Perms::READ;
    let w = Perms::WRITE;
    let x = Perms::EXEC;
    assert_eq!((r | w) & (w | x), w);
    assert_eq!((r | w) ^ (w | x), r | x);
    assert_eq!(Perms::all() - w, r | x);
    assert_eq!(!r, w | x);
    assert_eq!(!Perms::empty(), Perms::all());
    assert_eq!(!Perms::all(), Perms::empty());
    assert_eq!(!Wide::LOW, Wide::HIGH);
}

#[test]
fn assigning_operators_and_methods() {
    let mut p = Perms::empty();
    p |= Perms::READ;
    p.insert(Perms::EXEC);
    assert_eq!(p, Perms::READ | Perms::EXEC);
    p -= Perms::READ;
    assert_eq!(p, Perms::EXEC);
    p ^= Perms::all();
    assert_eq!(p, Perms::READ | Perms::WRITE);
    p &= Perms::WRITE | Perms::EXEC;
    assert_eq!(p, Perms::WRITE);
    p.toggle(Perms::READ | Perms::WRITE);
    assert_eq!(p, Perms::READ);
    p.remove(Perms::READ);
    assert!(p.is_empty());
}

#[test]
fn debug_output() {
    assert_eq!(
        format!("{:?}", Perms::READ | Perms::EXEC),
        "Perms(READ | EXEC)"
    );
    assert_eq!(
        format!("{:?}", Perms::EXEC | Perms::READ),
        "Perms(READ | EXEC)"
    );
    assert_eq!(format!("{:?}", Perms::empty()), "Perms(empty)");
    assert_eq!(format!("{:?}", Wide::all()), "Wide(LOW | HIGH)");
}

#[test]
fn derives_and_user_attributes() {
    let set: HashSet<Perms> = [Perms::READ, Perms::READ, Perms::WRITE]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
    assert!(Perms::READ < Perms::WRITE);
    let copy = Perms::EXEC;
    let again = copy;
    assert_eq!(copy, again);
}
