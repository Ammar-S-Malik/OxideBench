// OXIDEBENCH-CANARY-dcbb79b36ec4d45bf67fa675b4823945
use cast_slice::{
    CastError, Pod, bytes_of, bytes_of_mut, cast_slice, cast_slice_mut, from_bytes, read_all,
    read_unaligned,
};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
struct Point {
    x: f32,
    y: f32,
}

// SAFETY: two f32s, no padding.
unsafe impl Pod for Point {}

#[repr(C, align(8))]
struct Aligned([u8; 32]);

fn aligned() -> Aligned {
    let mut a = Aligned([0; 32]);
    for (i, b) in a.0.iter_mut().enumerate() {
        *b = u8::try_from(i).unwrap();
    }
    a
}

#[test]
fn widening_and_narrowing() {
    let words: [u32; 3] = [1, 0x0102_0304, u32::MAX];
    let bytes: &[u8] = cast_slice(&words).unwrap();
    assert_eq!(bytes.len(), 12);
    assert_eq!(&bytes[4..8], &0x0102_0304u32.to_ne_bytes());
    let back: &[u32] = cast_slice(bytes).unwrap();
    assert_eq!(back, words);
    let halves: &[u16] = cast_slice(&words).unwrap();
    assert_eq!(halves.len(), 6);
    let pairs: &[[u32; 2]] = cast_slice(&[1u32, 2, 3, 4][..]).unwrap();
    assert_eq!(pairs, [[1, 2], [3, 4]]);
    let a = aligned();
    let empty: &[u64] = cast_slice::<u8, u64>(&a.0[8..8]).unwrap();
    assert!(empty.is_empty());
    assert_eq!(cast_slice::<u8, u64>(&a.0[3..3]), Err(CastError::Alignment));
}

#[test]
fn checks_size_and_alignment() {
    let a = aligned();
    let ok: &[u64] = cast_slice(&a.0[8..24]).unwrap();
    assert_eq!(ok.len(), 2);
    assert_eq!(cast_slice::<u8, u64>(&a.0[1..9]), Err(CastError::Alignment));
    assert_eq!(cast_slice::<u8, u32>(&a.0[0..6]), Err(CastError::Size));
    assert_eq!(
        cast_slice::<u8, [u8; 0]>(&a.0[..]),
        Err(CastError::ZeroSized)
    );
    assert_eq!(cast_slice::<[u16; 0], u8>(&[]), Err(CastError::ZeroSized));
    let threes: &[[u8; 3]] = cast_slice(&a.0[0..9]).unwrap();
    assert_eq!(threes[2], [6, 7, 8]);
}

#[test]
fn mutation_through_casts() {
    let mut pts = [Point { x: 1.0, y: 2.0 }, Point { x: 3.0, y: 4.0 }];
    {
        let floats: &mut [f32] = cast_slice_mut(&mut pts).unwrap();
        assert_eq!(floats, [1.0, 2.0, 3.0, 4.0]);
        floats[3] = 9.5;
    }
    assert_eq!(pts[1], Point { x: 3.0, y: 9.5 });
    let raw = bytes_of_mut(&mut pts[0]);
    raw.copy_from_slice(&[0; 8]);
    assert_eq!(pts[0], Point { x: 0.0, y: 0.0 });
    let mut a = aligned();
    assert_eq!(
        cast_slice_mut::<u8, u16>(&mut a.0[1..5]),
        Err(CastError::Alignment)
    );
}

#[test]
fn single_values() {
    let v: u32 = 0xAABB_CCDD;
    assert_eq!(bytes_of(&v), v.to_ne_bytes());
    let a = aligned();
    let x: &u64 = from_bytes(&a.0[8..16]).unwrap();
    assert_eq!(x.to_ne_bytes(), [8, 9, 10, 11, 12, 13, 14, 15]);
    assert_eq!(from_bytes::<u64>(&a.0[8..24]), Err(CastError::Size));
    assert_eq!(from_bytes::<u64>(&a.0[8..12]), Err(CastError::Size));
    assert_eq!(from_bytes::<u32>(&a.0[1..5]), Err(CastError::Alignment));
    assert_eq!(from_bytes::<[u8; 0]>(&[]), Err(CastError::ZeroSized));
    let p: Point = read_unaligned(&bytes_of(&Point { x: 5.0, y: 6.0 })[..]).unwrap();
    assert_eq!(p.y, 6.0);
    let un: u32 = read_unaligned(&a.0[1..5]).unwrap();
    assert_eq!(un.to_ne_bytes(), [1, 2, 3, 4]);
    assert_eq!(read_unaligned::<u32>(&a.0[1..4]), Err(CastError::Size));
}

#[test]
fn reading_records_at_any_offset() {
    let a = aligned();
    let (vals, rest) = read_all::<u16>(&a.0[3..10]);
    assert_eq!(
        vals,
        [
            u16::from_ne_bytes([3, 4]),
            u16::from_ne_bytes([5, 6]),
            u16::from_ne_bytes([7, 8])
        ]
    );
    assert_eq!(rest, [9]);
    let (none, all) = read_all::<[u8; 0]>(&a.0[..4]);
    assert!(none.is_empty());
    assert_eq!(all.len(), 4);
    let (pts, rest) = read_all::<Point>(&[0u8; 17]);
    assert_eq!(pts.len(), 2);
    assert_eq!(rest.len(), 1);
}
