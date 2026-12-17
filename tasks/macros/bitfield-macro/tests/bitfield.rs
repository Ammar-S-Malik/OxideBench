// OXIDEBENCH-CANARY-5760d5bca881f0d2b7ed99d18e2b57f6
use bitfield_macro::{Field, bitfield};

bitfield! {
    /// Status register.
    pub struct Status(u32) {
        /// Device is ready.
        READY: 1,
        MODE: 3,
        COUNT: 8,
        RESERVED: 20
    }

    #[derive(PartialOrd, Ord)]
    struct Small(u8) {
        LOW: 4,
        HIGH: 4,
    }
}

mod inner {
    bitfield_macro::bitfield! {
        pub(crate) struct Wide(u64) {
            A: 32,
            B: 31,
            C: 1,
        }
    }
}

use inner::Wide;

#[test]
fn field_constants_have_running_offsets() {
    assert_eq!(
        Status::READY,
        Field {
            name: "READY",
            offset: 0,
            width: 1
        }
    );
    assert_eq!(
        Status::MODE,
        Field {
            name: "MODE",
            offset: 1,
            width: 3
        }
    );
    assert_eq!(
        Status::COUNT,
        Field {
            name: "COUNT",
            offset: 4,
            width: 8
        }
    );
    assert_eq!(Status::RESERVED.offset, 12);
    assert_eq!(Status::FIELDS.len(), 4);
    assert_eq!(Status::FIELDS[2].name, "COUNT");
    assert_eq!(
        Wide::C,
        Field {
            name: "C",
            offset: 63,
            width: 1
        }
    );
}

#[test]
fn get_set_with() {
    let mut s = Status::default();
    assert_eq!(s.bits(), 0);
    s.set(Status::READY, 1);
    s.set(Status::MODE, 0b101);
    s.set(Status::COUNT, 200);
    assert_eq!(s.get(Status::READY), 1);
    assert_eq!(s.get(Status::MODE), 5);
    assert_eq!(s.get(Status::COUNT), 200);
    assert_eq!(s.bits(), 1 | (5 << 1) | (200 << 4));
    s.set(Status::MODE, 2);
    assert_eq!(s.get(Status::MODE), 2);
    assert_eq!(
        s.get(Status::COUNT),
        200,
        "setting one field keeps the others"
    );
    let t = Status::default()
        .with(Status::RESERVED, (1 << 20) - 1)
        .with(Status::READY, 1);
    assert_eq!(t.bits(), 0xFFFF_F001);
    assert_eq!(t.get(Status::COUNT), 0);
}

#[test]
fn from_bits_round_trip() {
    let s = Status::from_bits(0xABCD_1234);
    assert_eq!(s.get(Status::READY), 0);
    assert_eq!(s.get(Status::MODE), 0b010);
    assert_eq!(s.get(Status::COUNT), 0x23);
    assert_eq!(s.get(Status::RESERVED), 0xABCD1);
    assert_eq!(Status::from_bits(s.bits()), s);
}

#[test]
fn other_storage_types() {
    let mut b = Small::from_bits(0xA5);
    assert_eq!(b.get(Small::LOW), 5);
    assert_eq!(b.get(Small::HIGH), 0xA);
    b.set(Small::HIGH, 0xF);
    assert_eq!(b.bits(), 0xF5);
    assert!(
        Small::from_bits(1) < Small::from_bits(2),
        "extra derives are kept"
    );

    let w = Wide::default()
        .with(Wide::A, u64::from(u32::MAX))
        .with(Wide::C, 1);
    assert_eq!(w.get(Wide::A), u64::from(u32::MAX));
    assert_eq!(w.get(Wide::B), 0);
    assert_eq!(w.bits(), 0x8000_0000_FFFF_FFFF);
}

#[test]
#[should_panic(expected = "does not fit")]
fn too_large_value_panics() {
    let mut s = Status::default();
    s.set(Status::MODE, 8);
}

#[test]
fn full_width_field() {
    bitfield! {
        struct All(u16) { X: 16 }
    }
    let mut a = All::default();
    a.set(All::X, u16::MAX);
    assert_eq!(a.get(All::X), u16::MAX);
    assert_eq!(a.bits(), u16::MAX);
}

#[test]
fn debug_lists_fields_in_order() {
    let s = Status::default()
        .with(Status::MODE, 3)
        .with(Status::COUNT, 9);
    assert_eq!(
        format!("{s:?}"),
        "Status { READY: 0, MODE: 3, COUNT: 9, RESERVED: 0 }"
    );
    assert_eq!(
        format!("{:?}", Small::from_bits(0x21)),
        "Small { LOW: 1, HIGH: 2 }"
    );
}

#[test]
fn copy_eq_hash() {
    use std::collections::HashSet;
    let a = Status::from_bits(3);
    let b = a;
    assert_eq!(a, b);
    let set: HashSet<Status> = [a, b, Status::from_bits(4)].into_iter().collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn empty_invocation_is_allowed() {
    bitfield! {}
}
