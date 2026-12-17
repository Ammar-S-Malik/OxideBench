// OXIDEBENCH-CANARY-33ed8027785aa55928a33faaf0e99f77
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use c_string_api::{
    StrList, oxb_copy_to, oxb_join, oxb_list_free, oxb_split, oxb_string_free, oxb_upper_in_place,
};

fn items(list: &StrList) -> Vec<String> {
    (0..list.len)
        .map(|i| {
            unsafe { CStr::from_ptr(*list.items.add(i)) }
                .to_str()
                .unwrap()
                .to_string()
        })
        .collect()
}

fn sep(c: u8) -> c_char {
    c_char::from_ne_bytes([c])
}

#[test]
fn splitting() {
    let s = CString::new("a,bb,,c").unwrap();
    let list = unsafe { oxb_split(s.as_ptr(), sep(b',')) };
    assert_eq!(items(&list), ["a", "bb", "", "c"]);
    unsafe { oxb_list_free(list) };

    let empty = CString::new("").unwrap();
    let list = unsafe { oxb_split(empty.as_ptr(), sep(b',')) };
    assert_eq!(items(&list), [""]);
    unsafe { oxb_list_free(list) };

    let none = unsafe { oxb_split(ptr::null(), sep(b',')) };
    assert!(none.items.is_null());
    assert_eq!(none.len, 0);
    unsafe { oxb_list_free(none) };

    let utf8 = CString::new("é;ü").unwrap();
    let list = unsafe { oxb_split(utf8.as_ptr(), sep(b';')) };
    assert_eq!(items(&list), ["é", "ü"]);
    unsafe { oxb_list_free(list) };
}

#[test]
fn joining() {
    let parts: Vec<CString> = ["x", "", "yz"]
        .iter()
        .map(|s| CString::new(*s).unwrap())
        .collect();
    let ptrs: Vec<*const c_char> = parts.iter().map(|c| c.as_ptr()).collect();
    let dash = CString::new(" - ").unwrap();
    let joined = unsafe { oxb_join(ptrs.as_ptr(), ptrs.len(), dash.as_ptr()) };
    assert_eq!(unsafe { CStr::from_ptr(joined) }.to_str(), Ok("x -  - yz"));
    unsafe { oxb_string_free(joined) };

    let none = unsafe { oxb_join(ptr::null(), 0, dash.as_ptr()) };
    assert_eq!(unsafe { CStr::from_ptr(none) }.to_bytes(), b"");
    unsafe { oxb_string_free(none) };

    assert!(unsafe { oxb_join(ptr::null(), 2, dash.as_ptr()) }.is_null());
    assert!(unsafe { oxb_join(ptrs.as_ptr(), 3, ptr::null()) }.is_null());
    let with_null = [parts[0].as_ptr(), ptr::null()];
    assert!(unsafe { oxb_join(with_null.as_ptr(), 2, dash.as_ptr()) }.is_null());
    unsafe { oxb_string_free(ptr::null_mut()) };
}

#[test]
fn split_then_join_round_trip() {
    let s = CString::new("one two  three").unwrap();
    let list = unsafe { oxb_split(s.as_ptr(), sep(b' ')) };
    let space = CString::new("_").unwrap();
    let joined = unsafe { oxb_join(list.items as *const *const c_char, list.len, space.as_ptr()) };
    assert_eq!(
        unsafe { CStr::from_ptr(joined) }.to_str(),
        Ok("one_two__three")
    );
    unsafe {
        oxb_string_free(joined);
        oxb_list_free(list);
    }
}

#[test]
fn upper_in_place() {
    let s = CString::new("Hello, wörld 42").unwrap();
    let raw = s.into_raw();
    let n = unsafe { oxb_upper_in_place(raw) };
    let back = unsafe { CString::from_raw(raw) };
    assert_eq!(n, "Hello, wörld 42".len());
    assert_eq!(back.to_str(), Ok("HELLO, WöRLD 42"));
    assert_eq!(unsafe { oxb_upper_in_place(ptr::null_mut()) }, 0);
}

#[test]
fn bounded_copy() {
    let src = CString::new("abcdef").unwrap();
    let mut buf = [sep(b'#'); 8];
    assert_eq!(unsafe { oxb_copy_to(src.as_ptr(), buf.as_mut_ptr(), 8) }, 6);
    assert_eq!(
        unsafe { CStr::from_ptr(buf.as_ptr()) }.to_bytes(),
        b"abcdef"
    );
    assert_eq!(buf[7], sep(b'#'), "nothing written past the NUL");

    let mut small = [sep(b'#'); 4];
    assert_eq!(
        unsafe { oxb_copy_to(src.as_ptr(), small.as_mut_ptr(), 4) },
        6
    );
    assert_eq!(unsafe { CStr::from_ptr(small.as_ptr()) }.to_bytes(), b"abc");

    let mut one = [sep(b'#'); 1];
    assert_eq!(unsafe { oxb_copy_to(src.as_ptr(), one.as_mut_ptr(), 1) }, 6);
    assert_eq!(one[0], 0);
    assert_eq!(unsafe { oxb_copy_to(src.as_ptr(), ptr::null_mut(), 0) }, 6);
    let mut b2 = [sep(b'#'); 2];
    assert_eq!(unsafe { oxb_copy_to(ptr::null(), b2.as_mut_ptr(), 2) }, 0);
    assert_eq!(b2[0], 0);
}
