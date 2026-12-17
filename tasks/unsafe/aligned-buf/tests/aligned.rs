// OXIDEBENCH-CANARY-8344e0e3ff9d9c8244e8f10cd970bcf7
use aligned_buf::{AlignedBuf, BadAlign};

fn aligned(b: &AlignedBuf) -> bool {
    b.as_ptr() as usize % b.align() == 0
}

#[test]
fn alignment_rules() {
    for align in [1, 2, 8, 64, 4096] {
        let b = AlignedBuf::new(align).unwrap();
        assert!(aligned(&b), "empty buffer pointer must be aligned too");
        assert_eq!((b.len(), b.capacity(), b.align()), (0, 0, align));
    }
    assert_eq!(AlignedBuf::new(0).unwrap_err(), BadAlign(0));
    assert_eq!(AlignedBuf::new(24).unwrap_err(), BadAlign(24));
    assert_eq!(AlignedBuf::new(8192).unwrap_err(), BadAlign(8192));
    assert!(AlignedBuf::zeroed(3, 3).is_err());
}

#[test]
fn growth_keeps_alignment_and_contents() {
    let mut b = AlignedBuf::new(64).unwrap();
    for i in 0..200u8 {
        b.push(i);
        assert!(aligned(&b));
    }
    assert_eq!(b.len(), 200);
    assert!(b.capacity() >= 200);
    assert_eq!(b[0], 0);
    assert_eq!(b[199], 199);
    assert!(b.iter().enumerate().all(|(i, &x)| usize::from(x) == i));
    b.extend_from_slice(&[7; 1000]);
    assert!(aligned(&b));
    assert_eq!(b.len(), 1200);
    assert_eq!(&b[198..202], &[198, 199, 7, 7]);
}

#[test]
fn capacity_policy() {
    let mut b = AlignedBuf::new(16).unwrap();
    b.push(1);
    assert_eq!(b.capacity(), 8, "first growth is at least 8");
    b.extend_from_slice(&[0; 8]);
    assert_eq!(b.capacity(), 16, "then at least doubles");
    b.reserve(100);
    assert!(b.capacity() >= 109);
    let c = AlignedBuf::with_capacity(50, 32).unwrap();
    assert!(c.capacity() >= 50);
    assert!(c.is_empty());
    assert!(aligned(&c));
}

#[test]
fn resizing_and_shrinking() {
    let mut b = AlignedBuf::zeroed(10, 8).unwrap();
    assert_eq!(&*b, &[0; 10]);
    b.resize(14, 0xAB);
    assert_eq!(&b[8..], &[0, 0, 0xAB, 0xAB, 0xAB, 0xAB]);
    b.resize(3, 9);
    assert_eq!(&*b, &[0, 0, 0]);
    b[1] = 5;
    b.as_mut_slice_check();
    b.truncate(10);
    assert_eq!(b.len(), 3);
    b.truncate(2);
    assert_eq!(&*b, &[0, 5]);
    b.shrink_to_fit();
    assert_eq!(b.capacity(), 2);
    assert!(aligned(&b));
    assert_eq!(&*b, &[0, 5]);
    b.clear();
    b.shrink_to_fit();
    assert_eq!(b.capacity(), 0);
    assert!(aligned(&b));
    b.extend_from_slice(b"again");
    assert_eq!(&*b, b"again");
}

trait Check {
    fn as_mut_slice_check(&mut self);
}

impl Check for AlignedBuf {
    fn as_mut_slice_check(&mut self) {
        let p = self.as_mut_ptr();
        assert_eq!(p as usize % self.align(), 0);
        for x in self.iter_mut() {
            *x += 1;
        }
        for x in self.iter_mut() {
            *x -= 1;
        }
    }
}

#[test]
fn clones_and_conversions() {
    let mut a = AlignedBuf::new(128).unwrap();
    a.extend_from_slice(b"hello");
    let mut c = a.clone();
    assert_eq!(c.align(), 128);
    assert!(aligned(&c));
    assert_eq!(a, c);
    c.push(b'!');
    assert_ne!(a, c);
    assert_eq!(a.into_vec(), b"hello".to_vec());
    assert_eq!(
        format!("{c:?}"),
        "AlignedBuf { align: 128, bytes: [104, 101, 108, 108, 111, 33] }"
    );
    let empty = AlignedBuf::new(4).unwrap();
    assert_eq!(empty.clone().capacity(), 0);
    assert_eq!(AlignedBuf::new(1).unwrap(), AlignedBuf::new(64).unwrap());
}

#[test]
fn sendable() {
    let mut b = AlignedBuf::zeroed(32, 32).unwrap();
    b[0] = 1;
    let b = std::thread::spawn(move || b.iter().map(|&x| u32::from(x)).sum::<u32>())
        .join()
        .unwrap();
    assert_eq!(b, 1);
    fn both<T: Send + Sync>() {}
    both::<AlignedBuf>();
}
