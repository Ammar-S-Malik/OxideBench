# A text pipeline that borrows whenever it can

Finish `src/lib.rs`. A `Pipeline` is a list of steps; each step takes a
`&str` and returns a `Cow<str>` that borrows from its input when it changes
nothing (or only takes a sub-slice). Running the pipeline must keep
borrowing from the caller's input for as long as every step so far has
borrowed, and allocate only when a step really produces new text. Standard
library only, no `unsafe`. Keep every public name and signature.

- `Pipeline::new()` is empty; `then(self, step)` appends a step. Any
  closure `for<'a> Fn(&'a str) -> Cow<'a, str>` that is `Send + Sync +
  'static` is a step.
- `run(&self, input)` applies the steps in order. The result is
  `Cow::Borrowed` and points into `input` whenever every step returned a
  borrow of what it was given (including a sub-slice). Once some step has
  returned `Owned`, later steps work on that owned text, and the result is
  `Owned`. A later step that returns a borrowed slice of owned text must not
  cause a second allocation for that step beyond copying the slice.
- `run_fields(&self, input, sep)` splits `input` on the character `sep`,
  runs the pipeline on each field, and returns the results in order. Fields
  the pipeline doesn't change borrow from `input`.
- The step constructors return steps that borrow when nothing changes:
  - `trim()`: removes leading and trailing whitespace.
  - `strip_prefix(p)`: removes `p` from the start if present.
  - `lowercase()`: lowercases; borrows if the text has no uppercase
    characters.
  - `replace(from, to)`: replaces every `from` with `to`; borrows if `from`
    doesn't occur. `from` must not be empty (panics otherwise, when the step
    is created).
  - `truncate_chars(n)`: keeps the first `n` characters (a borrowed
    sub-slice; never splits a character).
- `Pipeline` is `Send + Sync`.
