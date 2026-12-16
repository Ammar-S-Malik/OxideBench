# Make the memo cache compile

`src/lib.rs` defines `Memo`, a cache for an expensive `Fn(u64) -> String`. It
doesn't compile. Make it compile without changing any public name or
signature, and keep the documented behaviour:

- `get(key)` computes the value on first use, caches it, and returns it.
  `misses` counts how many times the function was called.
- `get_many(keys)` returns the value for every key, in order (duplicates
  allowed), computing each missing key once.
- `longest(a, b)` returns the longer of the two values, or `a`'s if they are
  the same length.

Don't clone the cached strings to get around the borrow checker, and don't use
`unsafe`. Standard library only.

The compiler says:

```text
error[E0502]: cannot borrow `self.cache` as mutable because it is also borrowed as immutable
  --> src/lib.rs:27:9
   |
21 |     pub fn get(&mut self, key: u64) -> &str {
   |                - let's call the lifetime of this reference `'1`
22 |         if let Some(v) = self.cache.get(&key) {
   |                          ---------- immutable borrow occurs here
23 |             return v;
   |                    - returning this value requires that `self.cache` is borrowed for `'1`
...
27 |         self.cache.insert(key, v);
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:35:22
   |
32 |     pub fn get_many(&mut self, keys: &[u64]) -> Vec<&str> {
   |                     - let's call the lifetime of this reference `'1`
...
35 |             out.push(self.get(k));
   |                      ^^^^ `*self` was mutably borrowed here in the previous iteration of the loop
36 |         }
37 |         out
   |         --- returning this value requires that `*self` is borrowed for `'1`

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:43:17
   |
41 |     pub fn longest(&mut self, a: u64, b: u64) -> &str {
   |                    - let's call the lifetime of this reference `'1`
42 |         let x = self.get(a);
   |                 ---- first mutable borrow occurs here
43 |         let y = self.get(b);
   |                 ^^^^ second mutable borrow occurs here
44 |         if y.len() > x.len() { y } else { x }
   |                                           - returning this value requires that `*self` is borrowed for `'1`

Some errors have detailed explanations: E0499, E0502.
For more information about an error, try `rustc --explain E0499`.
error: could not compile `memo-cache` (lib) due to 3 previous errors
```
