//! A small C API for string handling. Every function takes and returns
//! NUL-terminated C strings; memory returned by this library must be given
//! back to it with the matching `*_free` function.

use std::ffi::c_char;

/// A list of owned C strings, as returned by `oxb_split`.
#[repr(C)]
#[derive(Debug)]
pub struct StrList {
    pub items: *mut *mut c_char,
    pub len: usize,
}

/// Splits `input` on the byte `sep`. Empty pieces are kept, so `"a,,b"`
/// gives three items and `""` gives one empty item. A null `input` gives
/// `{ items: null, len: 0 }`. Free the result with `oxb_list_free`.
///
/// # Safety
/// `input` is null or points to a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_split(input: *const c_char, sep: c_char) -> StrList {
    let _ = (input, sep);
    todo!()
}

/// Frees a list from `oxb_split`, including every string in it. A list with
/// null `items` is ignored.
///
/// # Safety
/// `list` came from `oxb_split` and hasn't been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_list_free(list: StrList) {
    let _ = (list);
    todo!()
}

/// Joins `len` strings with `sep` between them. Returns null if `items` is
/// null while `len > 0`, or if any item or `sep` is null. Free the result
/// with `oxb_string_free`.
///
/// # Safety
/// `items` points to `len` pointers, each null or a NUL-terminated string;
/// `sep` is null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_join(
    items: *const *const c_char,
    len: usize,
    sep: *const c_char,
) -> *mut c_char {
    let _ = (items, len, sep);
    todo!()
}

/// Frees a string returned by this library. Null is ignored.
///
/// # Safety
/// `s` is null or came from this library and hasn't been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_string_free(s: *mut c_char) {
    let _ = (s);
    todo!()
}

/// Upper-cases ASCII letters in place and returns the string's length.
/// Null gives 0.
///
/// # Safety
/// `s` is null or points to a writable NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_upper_in_place(s: *mut c_char) -> usize {
    let _ = (s);
    todo!()
}

/// Copies `src` into `buf` (capacity `cap` bytes, NUL included), cutting it
/// short if needed; always NUL-terminates when `cap > 0`. Returns the length
/// of `src`, so a result `>= cap` means it was cut. Null `src` counts as "".
///
/// # Safety
/// `src` is null or a NUL-terminated string; `buf` points to `cap` writable
/// bytes (it may be null when `cap` is 0); they don't overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_copy_to(src: *const c_char, buf: *mut c_char, cap: usize) -> usize {
    let _ = (src, buf, cap);
    todo!()
}
