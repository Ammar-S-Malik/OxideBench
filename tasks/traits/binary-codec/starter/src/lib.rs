use std::fmt;

/// Types that can be written as bytes.
pub trait Encode {
    /// Appends this value's encoding to `out`.
    fn encode(&self, out: &mut Vec<u8>);
}

/// Types that can be read back from bytes.
pub trait Decode: Sized {
    /// Reads one value from the front of `input` and advances it.
    fn decode(input: &mut &[u8]) -> Result<Self, DecodeError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    UnexpectedEnd,
    InvalidBool(u8),
    InvalidTag(u8),
    InvalidUtf8,
    TrailingBytes(usize),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEnd => f.write_str("unexpected end of input"),
            Self::InvalidBool(b) => write!(f, "invalid bool byte {b}"),
            Self::InvalidTag(b) => write!(f, "invalid option tag {b}"),
            Self::InvalidUtf8 => f.write_str("invalid UTF-8"),
            Self::TrailingBytes(n) => write!(f, "{n} bytes left over"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[must_use]
pub fn to_bytes<T: Encode + ?Sized>(value: &T) -> Vec<u8> {
    let _ = value;
    todo!()
}

pub fn from_bytes<T: Decode>(bytes: &[u8]) -> Result<T, DecodeError> {
    let _ = bytes;
    todo!()
}
