// OXIDEBENCH-CANARY-8e481e5b707c7dde01e47d9cd0e983a1
use fixed_size_apis::{
    Header, bucketize, digits, flatten_rows, flatten_rows_mut, isqrts, midpoint, parse_header,
    seconds, trailer, transpose,
};

#[test]
fn headers() {
    let bytes = [b'O', b'X', b'B', b'1', 2, 0, 5, 0, 0, 0, 9, 8, 7];
    let (h, rest) = parse_header(&bytes).unwrap();
    assert_eq!(
        h,
        Header {
            magic: *b"OXB1",
            version: 2,
            len: 5
        }
    );
    assert_eq!(rest, [9, 8, 7]);
    assert_eq!(
        rest.as_ptr(),
        bytes[10..].as_ptr(),
        "rest borrows the input"
    );
    assert!(parse_header(&bytes[..9]).is_none());
    let (_, empty) = parse_header(&bytes[..10]).unwrap();
    assert!(empty.is_empty());
    assert_eq!(trailer(&[9, 0, 0, 1, 2]), Some(0x0000_0102));
    assert_eq!(trailer(&[1, 2, 3]), None);
}

#[test]
fn buckets_of_non_clone_vecs() {
    let b: [Vec<u32>; 3] = bucketize(&[3, 1, 4, 1, 5, 9, 2, 6]);
    assert_eq!(b, [vec![3, 9, 6], vec![1, 4, 1], vec![5, 2]]);
    let one: [Vec<u32>; 1] = bucketize(&[]);
    assert_eq!(one, [Vec::<u32>::new()]);
    let many: [Vec<u32>; 64] = bucketize(&[63, 64, 127]);
    assert_eq!(many[63], [63, 127]);
    assert_eq!(many[0], [64]);
}

#[test]
#[should_panic(expected = "bucket")]
fn zero_buckets_panic() {
    let _: [Vec<u32>; 0] = bucketize(&[1]);
}

#[test]
fn transposing() {
    assert_eq!(transpose([[1, 2, 3], [4, 5, 6]]), [[1, 4], [2, 5], [3, 6]]);
    assert_eq!(transpose([[7]]), [[7]]);
    let empty: [[i32; 2]; 0] = [];
    assert_eq!(transpose(empty), [[], []]);
}

#[test]
fn flattening_without_copying() {
    let mut rows = [[1u8, 2, 3], [4, 5, 6]];
    let p = rows.as_ptr().cast::<u8>();
    let flat = flatten_rows(&rows);
    assert_eq!(flat, [1, 2, 3, 4, 5, 6]);
    assert_eq!(flat.as_ptr(), p);
    flatten_rows_mut(&mut rows)[4] = 50;
    assert_eq!(rows[1], [4, 50, 6]);
    assert!(flatten_rows(&[]).is_empty());
}

#[test]
fn exact_integer_square_roots() {
    let big = u64::MAX;
    let near = 4_294_967_295u64 * 4_294_967_295; // (2^32 - 1)^2
    assert_eq!(
        isqrts(&[0, 1, 15, 16, 17, near, near - 1, big]),
        [0, 1, 3, 4, 4, 4_294_967_295, 4_294_967_294, 4_294_967_295]
    );
    let tricky = 9_007_199_254_740_993u64; // 2^53 + 1
    let r = isqrts(&[tricky * 3])[0];
    assert!(r * r <= tricky * 3 && (r + 1) * (r + 1) > tricky * 3);
}

#[test]
fn midpoints_and_digits() {
    assert_eq!(midpoint(u64::MAX, u64::MAX - 2), u64::MAX - 1);
    assert_eq!(midpoint(3, 4), 3);
    assert_eq!(midpoint(10, 0), 5);
    assert_eq!(midpoint(u64::MAX, 0), u64::MAX / 2);
    assert_eq!(
        [0, 9, 10, 99, 1_000_000, u64::MAX].map(digits),
        [1, 1, 2, 2, 7, 20]
    );
}

#[test]
fn borrowed_array() {
    let pairs = [('a', String::from("x")), ('b', String::from("yz"))];
    let s = seconds(&pairs);
    assert_eq!(s, ["x", "yz"]);
    assert_eq!(s[1].as_ptr(), pairs[1].1.as_ptr());
}
