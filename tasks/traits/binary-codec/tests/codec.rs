// OXIDEBENCH-CANARY-377eba9d28f753e57573bdf5f8a60dd3
use binary_codec::{Decode, DecodeError, Encode, from_bytes, to_bytes};

#[derive(Debug, PartialEq)]
struct User {
    id: u32,
    name: String,
    admin: bool,
    tags: Vec<String>,
    scores: Option<[u16; 2]>,
}

impl Encode for User {
    fn encode(&self, out: &mut Vec<u8>) {
        self.id.encode(out);
        self.name.encode(out);
        self.admin.encode(out);
        self.tags.encode(out);
        self.scores.encode(out);
    }
}

impl Decode for User {
    fn decode(input: &mut &[u8]) -> Result<Self, DecodeError> {
        Ok(User {
            id: u32::decode(input)?,
            name: String::decode(input)?,
            admin: bool::decode(input)?,
            tags: Vec::decode(input)?,
            scores: Option::decode(input)?,
        })
    }
}

#[test]
fn integers_are_little_endian() {
    assert_eq!(to_bytes(&0x0102_u16), [2, 1]);
    assert_eq!(to_bytes(&1u32), [1, 0, 0, 0]);
    assert_eq!(to_bytes(&-1i32), [255; 4]);
    assert_eq!(to_bytes(&258u64), [2, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(from_bytes::<i64>(&to_bytes(&i64::MIN)), Ok(i64::MIN));
    assert_eq!(from_bytes::<u8>(&[7]), Ok(7));
}

#[test]
fn strings_options_and_sequences() {
    assert_eq!(to_bytes("hi"), [2, 0, 0, 0, b'h', b'i']);
    assert_eq!(to_bytes(&String::from("é")), [2, 0, 0, 0, 0xc3, 0xa9]);
    assert_eq!(to_bytes(&Some(true)), [1, 1]);
    assert_eq!(to_bytes(&None::<u8>), [0]);
    assert_eq!(to_bytes(&vec![1u8, 2]), [2, 0, 0, 0, 1, 2]);
    assert_eq!(to_bytes(&[1u8, 2][..]), [2, 0, 0, 0, 1, 2]);
    assert_eq!(to_bytes(&[1u8, 2]), [1, 2]);
    assert_eq!(to_bytes(&(1u8, false, "x")), [1, 0, 1, 0, 0, 0, b'x']);
    let boxed: Box<str> = "ok".into();
    assert_eq!(to_bytes(&boxed), to_bytes("ok"));
    assert_eq!(to_bytes(&&&5u8), [5]);
}

#[test]
fn nested_round_trips() {
    let value: Vec<(String, Option<[u16; 2]>)> =
        vec![("a".into(), Some([1, 65535])), ("".into(), None)];
    let bytes = to_bytes(&value);
    assert_eq!(
        from_bytes::<Vec<(String, Option<[u16; 2]>)>>(&bytes),
        Ok(value)
    );
    let deep: Option<Box<Vec<Option<bool>>>> = Some(Box::new(vec![None, Some(false)]));
    assert_eq!(from_bytes(&to_bytes(&deep)), Ok(deep));
    let arr: [String; 3] = ["x".into(), "yy".into(), "zzz".into()];
    assert_eq!(from_bytes(&to_bytes(&arr)), Ok(arr));
}

#[test]
fn user_struct_round_trip() {
    let u = User {
        id: 7,
        name: "ana".into(),
        admin: true,
        tags: vec!["a".into(), "bc".into()],
        scores: Some([3, 4]),
    };
    let bytes = to_bytes(&u);
    assert_eq!(bytes.len(), 4 + 7 + 1 + (4 + 5 + 6) + 5);
    assert_eq!(from_bytes::<User>(&bytes), Ok(u));
}

#[test]
fn decode_errors() {
    assert_eq!(from_bytes::<u32>(&[1, 2]), Err(DecodeError::UnexpectedEnd));
    assert_eq!(from_bytes::<bool>(&[2]), Err(DecodeError::InvalidBool(2)));
    assert_eq!(
        from_bytes::<Option<u8>>(&[9, 1]),
        Err(DecodeError::InvalidTag(9))
    );
    assert_eq!(
        from_bytes::<String>(&[2, 0, 0, 0, 0xff, 0xfe]),
        Err(DecodeError::InvalidUtf8)
    );
    assert_eq!(
        from_bytes::<String>(&[5, 0, 0, 0, b'a']),
        Err(DecodeError::UnexpectedEnd)
    );
    assert_eq!(
        from_bytes::<u8>(&[1, 2, 3]),
        Err(DecodeError::TrailingBytes(2))
    );
    assert_eq!(
        from_bytes::<(u8, u8)>(&[1]),
        Err(DecodeError::UnexpectedEnd)
    );
}

#[test]
fn huge_count_does_not_allocate() {
    let bytes = [255, 255, 255, 255, 1, 2, 3];
    assert_eq!(
        from_bytes::<Vec<u64>>(&bytes),
        Err(DecodeError::UnexpectedEnd)
    );
    assert_eq!(
        from_bytes::<Vec<String>>(&bytes),
        Err(DecodeError::UnexpectedEnd)
    );
}

#[test]
fn decode_advances_the_input() {
    let bytes = to_bytes(&(300u16, "ab"));
    let mut input = &bytes[..];
    assert_eq!(u16::decode(&mut input), Ok(300));
    assert_eq!(input.len(), 6);
    assert_eq!(String::decode(&mut input), Ok("ab".into()));
    assert!(input.is_empty());
}
