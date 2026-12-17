//! A small C API for string handling. Every function takes and returns
//! NUL-terminated C strings; memory returned by this library must be given
//! back to it with the matching `*_free` function.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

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
    if input.is_null() {
        return StrList {
            items: ptr::null_mut(),
            len: 0,
        };
    }
    // SAFETY: the caller promises a NUL-terminated string.
    let bytes = unsafe { CStr::from_ptr(input) }.to_bytes();
    let sep = sep.to_ne_bytes()[0];
    let items: Box<[*mut c_char]> = bytes
        .split(|&b| b == sep)
        .map(|piece| {
            CString::new(piece)
                .expect("no NUL inside a C string")
                .into_raw()
        })
        .collect();
    let len = items.len();
    StrList {
        items: Box::into_raw(items).cast::<*mut c_char>(),
        len,
    }
}

/// Frees a list from `oxb_split`, including every string in it. A list with
/// null `items` is ignored.
///
/// # Safety
/// `list` came from `oxb_split` and hasn't been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_list_free(list: StrList) {
    if list.items.is_null() {
        return;
    }
    // SAFETY: `items` and `len` came from `Box::into_raw` of a boxed slice.
    let items = unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(list.items, list.len)) };
    for &s in &items {
        // SAFETY: each item came from `CString::into_raw`.
        drop(unsafe { CString::from_raw(s) });
    }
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
    if sep.is_null() || (items.is_null() && len > 0) {
        return ptr::null_mut();
    }
    let ptrs: &[*const c_char] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller promises `len` readable pointers.
        unsafe { std::slice::from_raw_parts(items, len) }
    };
    if ptrs.iter().any(|p| p.is_null()) {
        return ptr::null_mut();
    }
    // SAFETY: checked non-null; the caller promises NUL-terminated strings.
    let sep = unsafe { CStr::from_ptr(sep) }.to_bytes();
    let mut out = Vec::new();
    for (i, &p) in ptrs.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(sep);
        }
        // SAFETY: as above.
        out.extend_from_slice(unsafe { CStr::from_ptr(p) }.to_bytes());
    }
    CString::new(out)
        .expect("no NUL inside C strings")
        .into_raw()
}

/// Frees a string returned by this library. Null is ignored.
///
/// # Safety
/// `s` is null or came from this library and hasn't been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_string_free(s: *mut c_char) {
    if !s.is_null() {
        // SAFETY: `s` came from `CString::into_raw`.
        drop(unsafe { CString::from_raw(s) });
    }
}

/// Upper-cases ASCII letters in place and returns the string's length.
/// Null gives 0.
///
/// # Safety
/// `s` is null or points to a writable NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oxb_upper_in_place(s: *mut c_char) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut n = 0;
    loop {
        // SAFETY: every byte up to and including the NUL is readable and
        // writable.
        let p = unsafe { s.add(n) };
        // SAFETY: as above.
        let c = unsafe { p.read() };
        if c == 0 {
            return n;
        }
        let b = c.to_ne_bytes()[0];
        // SAFETY: as above.
        unsafe { p.write(c_char::from_ne_bytes([b.to_ascii_uppercase()])) };
        n += 1;
    }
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
    let bytes = if src.is_null() {
        &[][..]
    } else {
        // SAFETY: the caller promises a NUL-terminated string.
        unsafe { CStr::from_ptr(src) }.to_bytes()
    };
    if cap > 0 {
        let n = bytes.len().min(cap - 1);
        // SAFETY: `buf` has `cap > n` writable bytes and doesn't overlap
        // `src`.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr().cast::<c_char>(), buf, n);
            buf.add(n).write(0);
        }
    }
    bytes.len()
}
