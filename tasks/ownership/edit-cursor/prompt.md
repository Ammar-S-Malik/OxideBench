# A text buffer with a borrowing cursor

`src/lib.rs` sketches a text `Buffer` (a list of lines) and a `Cursor` that
mutably borrows it to edit at a position. Implement every `todo!()` so each
item does what its doc comment says, and add whatever else is needed for the
undo behaviour. Keep every public name and signature; you may change private
fields and helpers. Standard library only, no `unsafe`, no `Rc`/`RefCell`.

Details:

- Columns count chars, not bytes. `cursor(line, col)` clamps the line to the
  last line and the column to the end of that line.
- `insert` may contain `\n`: the line splits there, and the rest of the
  original line ends up after the inserted text. The cursor ends just after
  the inserted text.
- `left`/`right` wrap across line ends but never move past the start of the
  first line or the end of the last.
- `word_before` returns a slice of the current line: the run of
  alphanumeric chars and `_` that ends at the cursor (possibly empty).
- Undo works per cursor session: when a cursor is dropped, if the text
  differs from when the cursor was created, the earlier text is pushed as one
  undo step. Sessions that leave the text unchanged add nothing; edits made
  through `lines_mut` add nothing either (undo discards them along with the
  step it restores).
