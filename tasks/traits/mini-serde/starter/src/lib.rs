//! A tiny serialization framework: data types describe themselves through
//! `Serialize`, and output formats implement `Serializer`.

/// An output format. Each method consumes the serializer and finishes it.
pub trait Serializer: Sized {
    type Ok;
    type Error;
    type Seq: SerializeSeq<Ok = Self::Ok, Error = Self::Error>;
    type Map: SerializeMap<Ok = Self::Ok, Error = Self::Error>;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error>;
    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error>;
    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error>;
    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error>;
    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error>;
    fn serialize_none(self) -> Result<Self::Ok, Self::Error>;
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::Seq, Self::Error>;
    fn serialize_map(self, len: Option<usize>) -> Result<Self::Map, Self::Error>;
}

pub trait SerializeSeq {
    type Ok;
    type Error;
    fn element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeMap {
    type Ok;
    type Error;
    fn entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        k: &K,
        v: &V,
    ) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait Serialize {
    /// # Errors
    /// Whatever the serializer reports.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error>;
}

// TODO: implement `Serialize` for the standard types listed in the task.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonError {
    /// NaN or an infinity, which JSON can't represent.
    NonFinite,
    /// A map key that isn't a string or an integer.
    BadKey,
}

/// Writes compact JSON into a `String`.
pub struct Json<'a> {
    pub out: &'a mut String,
}

// TODO: `impl<'a> Serializer for Json<'a>`.

/// Serializes `value` to a JSON string.
///
/// # Errors
/// See [`JsonError`].
pub fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, JsonError> {
    let _ = value;
    todo!()
}

/// Counts values: every bool, number, string and none counts 1; sequences
/// and maps count their contents (keys included) but not themselves.
pub struct Count;

// TODO: `impl Serializer for Count` with `Ok = usize`.

/// How many scalar values `value` contains (see [`Count`]).
pub fn count_values<T: Serialize + ?Sized>(value: &T) -> usize {
    let _ = value;
    todo!()
}
