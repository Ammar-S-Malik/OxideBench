# Make the task board compile

`src/lib.rs` defines `Board`, a to-do list that logs what happens to it. It
doesn't compile. Make it compile without changing any public name or
signature, and keep the documented behaviour:

- `add(title, tags)` gives ids from 1 upwards, never reused (also not after
  `take_done`), and logs `added <id>: <title>`.
- `complete(id)` marks an open task done and logs `done <id>`; `false` if the
  task doesn't exist or is already done.
- `retag(from, to)` renames the tag on every task that has it, logs
  `retagged <id>` once per changed task in task order, and returns how many
  tasks changed.
- `take_done()` removes the finished tasks and returns them; both lists keep
  their order.
- `all_tags()` returns every tag in use, sorted, without duplicates.

Don't clone tasks to get around the borrow checker, and don't use `unsafe`.
Standard library only.

The compiler says:

```text
error[E0382]: use of moved value: `task`
  --> src/lib.rs:50:9
   |
42 |         let task = Task {
   |             ---- move occurs because `task` has type `Task`, which does not implement the `Copy` trait
...
48 |         self.tasks.push(task);
   |                         ---- value moved here
49 |         self.note(format!("added {}: {}", task.id, task.title));
50 |         task.id
   |         ^^^^^^^ value used here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
48 |         self.tasks.push(task.clone());
   |                             ++++++++

error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:80:17
   |
70 |           for task in &mut self.tasks {
   |           -           ---------------
   |           |           |
   |           |           first mutable borrow occurs here
   |  _________|           first borrow later used here
   | |
71 | |             let mut hit = false;
72 | |             for tag in &mut task.tags {
73 | |                 if tag == from {
...  |
80 | |                 self.note(format!("retagged {}", task.id));
   | |                 ^^^^ second mutable borrow occurs here
81 | |             }
82 | |         }
   | |_________- this for loop borrows `*self` mutably, preventing mutation within its body
   |
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection

error[E0507]: cannot move out of `*task` which is behind a shared reference
  --> src/lib.rs:93:27
   |
93 |                 done.push(*task);
   |                           ^^^^^ move occurs because `*task` has type `Task`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
93 -                 done.push(*task);
93 +                 done.push(task.clone());
   |

error[E0507]: cannot move out of `*task` which is behind a shared reference
  --> src/lib.rs:95:27
   |
95 |                 open.push(*task);
   |                           ^^^^^ move occurs because `*task` has type `Task`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
95 -                 open.push(*task);
95 +                 open.push(task.clone());
   |

error[E0596]: cannot borrow `tags` as mutable, as it is not declared as mutable
   --> src/lib.rs:105:13
    |
105 |         let tags: Vec<&str> = self
    |             ^^^^ not mutable
...
110 |         tags.sort_unstable();
    |         ---- cannot borrow as mutable
111 |         tags.dedup();
    |         ---- cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
105 |         let mut tags: Vec<&str> = self
    |             +++

Some errors have detailed explanations: E0382, E0499, E0507, E0596.
For more information about an error, try `rustc --explain E0382`.
error: could not compile `task-board` (lib) due to 5 previous errors
```
