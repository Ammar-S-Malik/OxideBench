// OXIDEBENCH-CANARY-8bf1aa0ea815a2f585c22b9b81ff7012
use bump_arena::Bump;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(align(32))]
struct Wide([u8; 32]);

#[test]
fn values_stay_valid_and_independent() {
    let bump = Bump::with_capacity(64);
    let mut a = bump.alloc(1u8);
    let mut b = bump.alloc(2u64);
    let mut c = bump.alloc(3u16);
    *a += 10;
    *b += 20;
    *c += 30;
    assert_eq!((*a, *b, *c), (11, 22, 33));
    assert_eq!(bump.allocated_bytes(), 1 + 8 + 2);
}

#[test]
fn alignment_is_respected() {
    let bump = Bump::with_capacity(100);
    for i in 0..20u8 {
        let small = bump.alloc(i);
        let mut wide = bump.alloc(Wide([i; 32]));
        let word = bump.alloc(u64::from(i)).into_mut();
        assert_eq!(std::ptr::from_mut(&mut *wide).addr() % 32, 0);
        assert_eq!(std::ptr::from_mut(word).addr() % 8, 0);
        assert_eq!(*small, i);
        assert_eq!(wide.0[31], i);
    }
}

#[test]
fn grows_with_new_chunks_and_old_references_survive() {
    let bump = Bump::with_capacity(16);
    let mut refs = Vec::new();
    for i in 0..200u32 {
        refs.push(bump.alloc(i).into_mut());
    }
    assert!(bump.chunk_count() > 1);
    for (i, r) in refs.iter_mut().enumerate() {
        **r *= 2;
        assert_eq!(**r, u32::try_from(i).unwrap() * 2);
    }
    let big = bump.alloc_slice_copy(&[7u8; 1000]).into_mut();
    assert_eq!(big.len(), 1000);
    assert!(big.iter().all(|&b| b == 7));
    assert_eq!(*refs[199], 398);
}

#[test]
fn slices_and_strings() {
    let bump = Bump::with_capacity(32);
    let mut s = bump.alloc_str("hello, bump");
    s.make_ascii_uppercase();
    let mut nums = bump.alloc_slice_copy(&[1i32, 2, 3]);
    nums[1] = 20;
    let squares = bump.alloc_slice_fill_iter((1..6u32).map(|x| u64::from(x * x)));
    assert_eq!(&*s, "HELLO, BUMP");
    assert_eq!(*nums, [1, 20, 3]);
    assert_eq!(*squares, [1, 4, 9, 16, 25]);
    assert_eq!(format!("{nums:?}"), "[1, 20, 3]");
    let empty: &mut [u64] = bump.alloc_slice_copy(&[]).into_mut();
    assert!(empty.is_empty());
    assert_eq!(&*bump.alloc_str(""), "");
}

#[test]
fn zero_sized_values() {
    let bump = Bump::with_capacity(8);
    let before = bump.allocated_bytes();
    let unit = bump.alloc(()).into_mut();
    let arr = bump.alloc([0u64; 0]);
    assert_eq!(*unit, ());
    assert!(arr.is_empty());
    assert_eq!(bump.allocated_bytes(), before);
}

#[test]
fn reset_reuses_the_largest_chunk() {
    let mut bump = Bump::with_capacity(16);
    for i in 0..100u64 {
        bump.alloc(i);
    }
    assert!(bump.chunk_count() > 1);
    bump.reset();
    assert_eq!(bump.chunk_count(), 1);
    assert_eq!(bump.allocated_bytes(), 0);
    let mut x = bump.alloc(5u64);
    *x += 1;
    assert_eq!(*x, 6);
    let mut many = Vec::new();
    for i in 0..60u64 {
        many.push(bump.alloc(i));
    }
    assert_eq!(bump.chunk_count(), 1, "the kept chunk is large enough");
    assert_eq!(*many[59], 59);
}

#[test]
fn references_to_borrowed_data_are_allowed() {
    let text = String::from("borrowed");
    let bump = Bump::with_capacity(64);
    let r: &mut &str = bump.alloc(text.as_str()).into_mut();
    *r = &r[..6];
    assert_eq!(*r, "borrow");
}

#[test]
#[should_panic(expected = "drop")]
fn types_that_need_drop_are_rejected() {
    let bump = Bump::with_capacity(64);
    let _ = bump.alloc(String::from("leak"));
}

#[test]
#[should_panic(expected = "fewer")]
fn lying_iterators_are_caught() {
    struct Liar(u8);
    impl Iterator for Liar {
        type Item = u8;
        fn next(&mut self) -> Option<u8> {
            if self.0 == 0 {
                None
            } else {
                self.0 -= 1;
                Some(self.0)
            }
        }
    }
    impl ExactSizeIterator for Liar {
        fn len(&self) -> usize {
            10
        }
    }
    let bump = Bump::with_capacity(64);
    let _ = bump.alloc_slice_fill_iter(Liar(3));
}

#[test]
fn bump_refs_are_send_when_the_value_is() {
    fn send<T: Send>(_: &T) {}
    let bump = Bump::with_capacity(16);
    let r = bump.alloc(1u32);
    send(&r);
    let moved = std::thread::scope(|s| s.spawn(move || *r + 1).join().unwrap());
    assert_eq!(moved, 2);
}
