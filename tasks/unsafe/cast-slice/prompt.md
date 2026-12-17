# Casting plain-old-data safely

`src/lib.rs` defines an `unsafe trait Pod` for types with no padding that
are valid for any bit pattern, implemented for the primitive numbers and
arrays of `Pod`. Implement the functions marked `todo!()` with `unsafe`
code that is sound for every input; safe callers must never be able to
cause undefined behaviour. Standard library only. Keep every public name
and signature. The hidden tests also run under Miri.

- `cast_slice::<A, B>(a)` views `&[A]` as `&[B]` over the same memory, with
  length `bytes / size_of::<B>()`. Errors, checked in this order:
  `ZeroSized` if `A` or `B` is zero-sized; `Alignment` if the slice's start
  isn't aligned for `B`; `Size` if its length in bytes isn't a multiple of
  `B`'s size. An empty slice may cast to an empty slice when aligned.
  `cast_slice_mut` does the same mutably.
- `bytes_of` / `bytes_of_mut` view one value as its bytes.
- `from_bytes::<T>(b)` views exactly `size_of::<T>()` bytes as `&T`:
  `ZeroSized` for a zero-sized `T`, then `Size` if the length differs, then
  `Alignment`.
- `read_unaligned::<T>(b)` copies a `T` out of exactly `size_of::<T>()`
  bytes at any address (`Size` otherwise).
- `read_all::<T>(b)` copies out as many whole `T`s as fit, from any
  address, and returns them with the leftover bytes; for a zero-sized `T`
  it returns no items and all the bytes.
