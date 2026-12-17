use crate::pointer::{Pointer, PointerError, index};
use crate::value::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Add { path: String, value: Value },
    Remove { path: String },
    Replace { path: String, value: Value },
    Move { from: String, path: String },
    Copy { from: String, path: String },
    Test { path: String, value: Value },
}

#[derive(Debug, Clone, PartialEq)]
pub enum PatchError {
    /// Operation number `op` (from 0) failed.
    Pointer { op: usize, error: PointerError },
    /// A `test` operation found a different value.
    TestFailed { op: usize },
    /// A `move` into one of its own children.
    MoveIntoChild { op: usize },
}

/// Applies the operations in order. Either all of them succeed or the
/// document is left unchanged.
///
/// # Errors
/// The first failing operation.
pub fn apply_patch(doc: &mut Value, ops: &[Op]) -> Result<(), PatchError> {
    let mut work = doc.clone();
    for (n, op) in ops.iter().enumerate() {
        apply_one(&mut work, op).map_err(|e| match e {
            Failure::Pointer(error) => PatchError::Pointer { op: n, error },
            Failure::Test => PatchError::TestFailed { op: n },
            Failure::MoveIntoChild => PatchError::MoveIntoChild { op: n },
        })?;
    }
    *doc = work;
    Ok(())
}

enum Failure {
    Pointer(PointerError),
    Test,
    MoveIntoChild,
}

impl From<PointerError> for Failure {
    fn from(e: PointerError) -> Self {
        Failure::Pointer(e)
    }
}

fn apply_one(doc: &mut Value, op: &Op) -> Result<(), Failure> {
    match op {
        Op::Add { path, value } => add(doc, &Pointer::parse(path)?, value.clone()),
        Op::Remove { path } => remove(doc, &Pointer::parse(path)?).map(drop),
        Op::Replace { path, value } => {
            *Pointer::parse(path)?.get_mut(doc)? = value.clone();
            Ok(())
        }
        Op::Move { from, path } => {
            let from = Pointer::parse(from)?;
            let to = Pointer::parse(path)?;
            if to != from && to.starts_with(&from) {
                return Err(Failure::MoveIntoChild);
            }
            let v = remove(doc, &from)?;
            add(doc, &to, v)
        }
        Op::Copy { from, path } => {
            let v = Pointer::parse(from)?.get(doc)?.clone();
            add(doc, &Pointer::parse(path)?, v)
        }
        Op::Test { path, value } => {
            if Pointer::parse(path)?.get(doc)? == value {
                Ok(())
            } else {
                Err(Failure::Test)
            }
        }
    }
}

/// Adds or replaces an object member, or inserts into an array (`-`
/// appends). Adding at the root replaces the whole document.
fn add(doc: &mut Value, at: &Pointer, value: Value) -> Result<(), Failure> {
    let Some((parent, last)) = at.split_last() else {
        *doc = value;
        return Ok(());
    };
    match parent.get_mut(doc)? {
        Value::Object(fields) => {
            if let Some(slot) = fields.iter_mut().find(|(k, _)| k == last) {
                slot.1 = value;
            } else {
                fields.push((last.to_string(), value));
            }
            Ok(())
        }
        Value::Array(items) => {
            let i = if last == "-" {
                items.len()
            } else {
                index(last)?
            };
            if i > items.len() {
                return Err(PointerError::NotFound.into());
            }
            items.insert(i, value);
            Ok(())
        }
        _ => Err(PointerError::NotFound.into()),
    }
}

fn remove(doc: &mut Value, at: &Pointer) -> Result<Value, Failure> {
    let Some((parent, last)) = at.split_last() else {
        return Ok(std::mem::replace(doc, Value::Null));
    };
    match parent.get_mut(doc)? {
        Value::Object(fields) => {
            let i = fields
                .iter()
                .position(|(k, _)| k == last)
                .ok_or(PointerError::NotFound)?;
            Ok(fields.remove(i).1)
        }
        Value::Array(items) => {
            let i = index(last)?;
            if i >= items.len() {
                return Err(PointerError::NotFound.into());
            }
            Ok(items.remove(i))
        }
        _ => Err(PointerError::NotFound.into()),
    }
}
