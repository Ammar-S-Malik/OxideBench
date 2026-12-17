# Make the inventory compile

`src/lib.rs` is a small stock-keeping inventory. Its author wrote it the way
they would in a garbage-collected language, and it doesn't compile. Make it
compile and behave as its doc comments and the notes below describe. Keep
every public name and signature. Standard library only, no `unsafe`, no
extra crates, and no `Rc`, `RefCell` or `clone()` of whole items to dodge the
borrow checker.

- The log records changes in the order they happen: `add <name> <qty>` for
  every `add` call, `restock <name> <amount>` for each restocked item (in
  item order, after the restock), `rename <old> <new>` and
  `transfer <n> <from> <to>` for successful calls only.
- `take_tagged` must remove every tagged item, including tagged items next
  to each other, and keep the order of the rest.
- A failed `rename` or `transfer` changes nothing.

The compiler says:

```text
error[E0308]: mismatched types
   --> src/lib.rs:121:32
    |
121 |                 item.tags.push(tag);
    |                           ---- ^^^ expected `String`, found `&str`
    |                           |
    |                           arguments to this method are incorrect
    |
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:962:11
help: try using a conversion method
    |
121 |                 item.tags.push(tag.to_string());
    |                                   ++++++++++++

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:39:13
   |
36 |     pub fn add(&mut self, name: &str, qty: u32) -> &mut Item {
   |                - let's call the lifetime of this reference `'1`
37 |         if let Some(item) = self.items.iter_mut().find(|i| i.name == name) {
   |                             ---------- first mutable borrow occurs here
38 |             item.qty += qty;
39 |             self.record(format!("add {name} {qty}"));
   |             ^^^^ second mutable borrow occurs here
40 |             return item;
   |                    ---- returning this value requires that `self.items` is borrowed for `'1`

error[E0499]: cannot borrow `self.items` as mutable more than once at a time
  --> src/lib.rs:43:9
   |
36 |     pub fn add(&mut self, name: &str, qty: u32) -> &mut Item {
   |                - let's call the lifetime of this reference `'1`
37 |         if let Some(item) = self.items.iter_mut().find(|i| i.name == name) {
   |                             ---------- first mutable borrow occurs here
...
40 |             return item;
   |                    ---- returning this value requires that `self.items` is borrowed for `'1`
...
43 |         self.items.push(Item {
   |         ^^^^^^^^^^ second mutable borrow occurs here

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:48:9
   |
36 |     pub fn add(&mut self, name: &str, qty: u32) -> &mut Item {
   |                - let's call the lifetime of this reference `'1`
37 |         if let Some(item) = self.items.iter_mut().find(|i| i.name == name) {
   |                             ---------- first mutable borrow occurs here
...
40 |             return item;
   |                    ---- returning this value requires that `self.items` is borrowed for `'1`
...
48 |         self.record(format!("add {name} {qty}"));
   |         ^^^^ second mutable borrow occurs here

error[E0382]: borrow of moved value: `name`
  --> src/lib.rs:48:35
   |
42 |         let name = name.to_string();
   |             ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
43 |         self.items.push(Item {
44 |             name,
   |             ---- value moved here
...
48 |         self.record(format!("add {name} {qty}"));
   |                                   ^^^^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
44 |             name: name.clone(),
   |                 ++++++++++++++

error[E0499]: cannot borrow `self.items` as mutable more than once at a time
  --> src/lib.rs:49:9
   |
36 |     pub fn add(&mut self, name: &str, qty: u32) -> &mut Item {
   |                - let's call the lifetime of this reference `'1`
37 |         if let Some(item) = self.items.iter_mut().find(|i| i.name == name) {
   |                             ---------- first mutable borrow occurs here
...
40 |             return item;
   |                    ---- returning this value requires that `self.items` is borrowed for `'1`
...
49 |         self.items.last_mut().expect("just pushed")
   |         ^^^^^^^^^^ second mutable borrow occurs here

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:60:17
   |
56 |           for item in &mut self.items {
   |           -           ---------------
   |           |           |
   |           |           first mutable borrow occurs here
   |  _________|           first borrow later used here
   | |
57 | |             if item.qty < threshold {
58 | |                 item.qty += amount;
59 | |                 restocked.push(item.name.clone());
60 | |                 self.record(format!("restock {} {amount}", item.name));
   | |                 ^^^^ second mutable borrow occurs here
61 | |             }
62 | |         }
   | |_________- this for loop borrows `*self` mutably, preventing mutation within its body
   |
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection

error[E0502]: cannot borrow `*self` as immutable because it is also borrowed as mutable
  --> src/lib.rs:71:12
   |
68 |         let Some(item) = self.items.iter_mut().find(|i| i.name == old) else {
   |                          ---------- mutable borrow occurs here
...
71 |         if self.get(new).is_some() {
   |            ^^^^ immutable borrow occurs here
...
74 |         item.name = new.to_string();
   |         --------- mutable borrow later used here

error[E0502]: cannot borrow `self.items` as mutable because it is also borrowed as immutable
  --> src/lib.rs:84:28
   |
82 |           for (i, item) in self.items.iter().enumerate() {
   |           -                -----------------------------
   |           |                |
   |           |                immutable borrow occurs here
   |  _________|                immutable borrow later used here
   | |
83 | |             if item.tags.iter().any(|t| t == tag) {
84 | |                 taken.push(self.items.remove(i));
   | |                            ^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
85 | |             }
86 | |         }
   | |_________- this for loop borrows `self.items` immutably, preventing mutation within its body
   |
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection

error[E0499]: cannot borrow `self.items` as mutable more than once at a time
   --> src/lib.rs:104:19
    |
 99 |           let src = self
    |  ___________________-
100 | |             .items
    | |__________________- first mutable borrow occurs here
...
104 |           let dst = self
    |  ___________________^
105 | |             .items
    | |__________________^ second mutable borrow occurs here
...
109 |           if src.qty < n {
    |              ------- first borrow later used here

error[E0507]: cannot move out of `i.name` which is behind a shared reference
   --> src/lib.rs:133:28
    |
133 |                 let name = i.name;
    |                            ^^^^^^ move occurs because `i.name` has type `String`, which does not implement the `Copy` trait
    |
help: consider borrowing here
    |
133 |                 let name = &i.name;
    |                            +
help: consider cloning the value if the performance cost is acceptable
    |
133 |                 let name = i.name.clone();
    |                                  ++++++++

Some errors have detailed explanations: E0308, E0382, E0499, E0502, E0507.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `inventory-borrows` (lib) due to 11 previous errors
```
