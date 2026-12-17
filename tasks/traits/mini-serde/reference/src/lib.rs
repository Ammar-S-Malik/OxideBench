//! A tiny serialization framework: data types describe themselves through
//! `Serialize`, and output formats implement `Serializer`.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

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

macro_rules! signed {
    ($($t:ty),*) => {$(
        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_i64(i64::from(*self))
            }
        }
    )*};
}
macro_rules! unsigned {
    ($($t:ty),*) => {$(
        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_u64(u64::from(*self))
            }
        }
    )*};
}
signed!(i8, i16, i32, i64);
unsigned!(u8, u16, u32, u64);

impl Serialize for usize {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(u64::try_from(*self).expect("usize fits in u64"))
    }
}

impl Serialize for bool {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bool(*self)
    }
}

impl Serialize for f64 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(*self)
    }
}

impl Serialize for f32 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(f64::from(*self))
    }
}

impl Serialize for str {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self)
    }
}

impl Serialize for String {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self)
    }
}

impl Serialize for char {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.encode_utf8(&mut [0; 4]))
    }
}

impl<T: Serialize + ?Sized> Serialize for &T {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(s)
    }
}

impl<T: Serialize + ?Sized> Serialize for Box<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(s)
    }
}

impl<T: Serialize> Serialize for Option<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Some(v) => v.serialize(s),
            None => s.serialize_none(),
        }
    }
}

impl<T: Serialize> Serialize for [T] {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.len()))?;
        for v in self {
            seq.element(v)?;
        }
        seq.end()
    }
}

impl<T: Serialize, const N: usize> Serialize for [T; N] {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(s)
    }
}

impl<T: Serialize> Serialize for Vec<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(s)
    }
}

macro_rules! tuple {
    ($($n:tt $t:ident),+) => {
        impl<$($t: Serialize),+> Serialize for ($($t,)+) {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let mut seq = s.serialize_seq(Some([$($n),+].len()))?;
                $(seq.element(&self.$n)?;)+
                seq.end()
            }
        }
    };
}
tuple!(0 A);
tuple!(0 A, 1 B);
tuple!(0 A, 1 B, 2 C);
tuple!(0 A, 1 B, 2 C, 3 D);

impl<K: Serialize, V: Serialize> Serialize for BTreeMap<K, V> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.len()))?;
        for (k, v) in self {
            map.entry(k, v)?;
        }
        map.end()
    }
}

impl<K: Serialize + Ord, V: Serialize, H> Serialize for HashMap<K, V, H> {
    /// Entries are written in key order so output is deterministic.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut entries: Vec<(&K, &V)> = self.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));
        let mut map = s.serialize_map(Some(entries.len()))?;
        for (k, v) in entries {
            map.entry(k, v)?;
        }
        map.end()
    }
}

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

/// Serializes `value` to a JSON string.
///
/// # Errors
/// See [`JsonError`].
pub fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, JsonError> {
    let mut out = String::new();
    value.serialize(Json { out: &mut out })?;
    Ok(out)
}

fn write_json_str(out: &mut String, v: &str) {
    out.push('"');
    for c in v.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl<'a> Serializer for Json<'a> {
    type Ok = ();
    type Error = JsonError;
    type Seq = JsonSeq<'a>;
    type Map = JsonMap<'a>;

    fn serialize_bool(self, v: bool) -> Result<(), JsonError> {
        self.out.push_str(if v { "true" } else { "false" });
        Ok(())
    }
    fn serialize_i64(self, v: i64) -> Result<(), JsonError> {
        let _ = write!(self.out, "{v}");
        Ok(())
    }
    fn serialize_u64(self, v: u64) -> Result<(), JsonError> {
        let _ = write!(self.out, "{v}");
        Ok(())
    }
    fn serialize_f64(self, v: f64) -> Result<(), JsonError> {
        if !v.is_finite() {
            return Err(JsonError::NonFinite);
        }
        let _ = write!(self.out, "{v:?}");
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<(), JsonError> {
        write_json_str(self.out, v);
        Ok(())
    }
    fn serialize_none(self) -> Result<(), JsonError> {
        self.out.push_str("null");
        Ok(())
    }
    fn serialize_seq(self, _len: Option<usize>) -> Result<JsonSeq<'a>, JsonError> {
        self.out.push('[');
        Ok(JsonSeq {
            out: self.out,
            first: true,
        })
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<JsonMap<'a>, JsonError> {
        self.out.push('{');
        Ok(JsonMap {
            out: self.out,
            first: true,
        })
    }
}

pub struct JsonSeq<'a> {
    out: &'a mut String,
    first: bool,
}

impl SerializeSeq for JsonSeq<'_> {
    type Ok = ();
    type Error = JsonError;
    fn element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), JsonError> {
        if !std::mem::take(&mut self.first) {
            self.out.push(',');
        }
        v.serialize(Json { out: self.out })
    }
    fn end(self) -> Result<(), JsonError> {
        self.out.push(']');
        Ok(())
    }
}

pub struct JsonMap<'a> {
    out: &'a mut String,
    first: bool,
}

impl SerializeMap for JsonMap<'_> {
    type Ok = ();
    type Error = JsonError;
    fn entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        k: &K,
        v: &V,
    ) -> Result<(), JsonError> {
        if !std::mem::take(&mut self.first) {
            self.out.push(',');
        }
        let key = k.serialize(KeyName)?;
        write_json_str(self.out, &key);
        self.out.push(':');
        v.serialize(Json { out: self.out })
    }
    fn end(self) -> Result<(), JsonError> {
        self.out.push('}');
        Ok(())
    }
}

/// Turns a map key into the string JSON needs.
struct KeyName;

impl Serializer for KeyName {
    type Ok = String;
    type Error = JsonError;
    type Seq = Rejected;
    type Map = Rejected;

    fn serialize_bool(self, _: bool) -> Result<String, JsonError> {
        Err(JsonError::BadKey)
    }
    fn serialize_i64(self, v: i64) -> Result<String, JsonError> {
        Ok(v.to_string())
    }
    fn serialize_u64(self, v: u64) -> Result<String, JsonError> {
        Ok(v.to_string())
    }
    fn serialize_f64(self, _: f64) -> Result<String, JsonError> {
        Err(JsonError::BadKey)
    }
    fn serialize_str(self, v: &str) -> Result<String, JsonError> {
        Ok(v.to_string())
    }
    fn serialize_none(self) -> Result<String, JsonError> {
        Err(JsonError::BadKey)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Rejected, JsonError> {
        Err(JsonError::BadKey)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Rejected, JsonError> {
        Err(JsonError::BadKey)
    }
}

/// Never constructed: key serializers reject sequences and maps.
pub enum Rejected {}

impl SerializeSeq for Rejected {
    type Ok = String;
    type Error = JsonError;
    fn element<T: Serialize + ?Sized>(&mut self, _: &T) -> Result<(), JsonError> {
        match *self {}
    }
    fn end(self) -> Result<String, JsonError> {
        match self {}
    }
}

impl SerializeMap for Rejected {
    type Ok = String;
    type Error = JsonError;
    fn entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        _: &K,
        _: &V,
    ) -> Result<(), JsonError> {
        match *self {}
    }
    fn end(self) -> Result<String, JsonError> {
        match self {}
    }
}

/// Counts values: every bool, number, string and none counts 1; sequences
/// and maps count their contents (keys included) but not themselves.
pub struct Count;

pub struct CountAcc(usize);

impl Serializer for Count {
    type Ok = usize;
    type Error = std::convert::Infallible;
    type Seq = CountAcc;
    type Map = CountAcc;

    fn serialize_bool(self, _: bool) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_i64(self, _: i64) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_u64(self, _: u64) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_f64(self, _: f64) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_str(self, _: &str) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_none(self) -> Result<usize, Self::Error> {
        Ok(1)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<CountAcc, Self::Error> {
        Ok(CountAcc(0))
    }
    fn serialize_map(self, _: Option<usize>) -> Result<CountAcc, Self::Error> {
        Ok(CountAcc(0))
    }
}

impl SerializeSeq for CountAcc {
    type Ok = usize;
    type Error = std::convert::Infallible;
    fn element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        self.0 += v.serialize(Count)?;
        Ok(())
    }
    fn end(self) -> Result<usize, Self::Error> {
        Ok(self.0)
    }
}

impl SerializeMap for CountAcc {
    type Ok = usize;
    type Error = std::convert::Infallible;
    fn entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        k: &K,
        v: &V,
    ) -> Result<(), Self::Error> {
        self.0 += k.serialize(Count)? + v.serialize(Count)?;
        Ok(())
    }
    fn end(self) -> Result<usize, Self::Error> {
        Ok(self.0)
    }
}

/// How many scalar values `value` contains (see [`Count`]).
pub fn count_values<T: Serialize + ?Sized>(value: &T) -> usize {
    match value.serialize(Count) {
        Ok(n) => n,
        Err(never) => match never {},
    }
}
