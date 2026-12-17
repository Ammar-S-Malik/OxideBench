# Contributing to OxideBench

The most useful contribution is a new task. A good task is original, tests one
thing Rust makes hard, and has a reference solution a careful human would write.

## Writing a task

1. Copy an existing task folder in the right category under `tasks/`.
2. Edit `task.toml`:
   - `id` must match the folder name; `category` must match the parent folder.
   - `date`: when the task's key material appeared (a Rust release, a crate
     release, an API stabilisation), or today for timeless tasks.
   - `canary`: `OXIDEBENCH-CANARY-` plus a fresh random id
     (`uuidgen | tr -d -`). Put the same string as a comment on the first line
     of every file in `tests/`.
   - `needs_miri = true` and `allow_unsafe = true` for `unsafe` tasks.
   - `allowed_crates`: crates a solution may add beyond the starter's.
   - `ai_assisted = true` if an AI tool helped write it. That's allowed, but a
     person must review every line.
3. Write `prompt.md` as a complete spec: the hidden tests may only check what
   the prompt states.
4. `starter/` must build (except repair tasks) but fail the tests.
   `reference/` must pass everything with zero warnings and be rustfmt-clean.
   Both need the same `Cargo.lock`.
5. Put hidden tests in `tests/` as integration tests. They're checked against
   the public API only.
6. Run the checks:

   ```sh
   cargo build --release --manifest-path grader/Cargo.toml
   grader/target/release/oxb-grade lint tasks
   grader/target/release/oxb-grade check tasks/<category>/<id> --sandbox local
   ```

   `lint` is quick: it checks every task's metadata and layout, and that no
   two tasks share an id or canary. `check` builds and tests your task.

   `--sandbox local` runs code directly on your machine; that's fine for tasks
   you wrote. Use the default Docker sandbox for anything else.

## What makes a good task

- **One idea Rust makes hard.** The difficulty should come from Rust (the
  borrow checker, lifetimes, `Send`/`Sync`, trait coherence, `Pin`, macro
  hygiene, undefined behaviour), not from an obscure algorithm.
- **The prompt is the whole spec.** A careful person who reads only
  `prompt.md` and the starter must be able to pass. Give exact error
  variants, ordering rules, tie-breaks and panic messages the tests check.
- **Tests that catch plausible wrong answers.** Before you open the pull
  request, write at least one solution that is almost right (wrong
  tie-break, missing edge case, a `clone` that shouldn't be there, a leak)
  and make sure a test fails on it. Test edge cases: empty input, one
  element, duplicates, wrap-around, cancellation, drop order.
- **Types that force the hard part.** Make values non-`Clone` when the task
  is about moving them; use `Rc` counts, `Drop` counters or thread checks to
  prove ownership claims; check `Send`/`Sync` with a generic assert function.
- **Deterministic.** No timing-dependent assertions beyond generous bounds,
  no network, no randomness without a fixed seed. Async tests should use a
  paused or current-thread runtime where they can.
- **Small.** Most tasks are one `src/lib.rs` of 100–300 lines in the
  reference. Multi-file tasks are 3–6 files.

### Patterns by category

- **repair:** start from a correct reference, break it in ways a real person
  would (missing lifetimes, a trait that isn't dyn compatible, a missing
  `Send` bound, a borrow held across a mutation), and paste the real
  compiler output into the prompt. Tests then check behaviour, so a fix that
  only silences the compiler fails.
- **multifile:** start from a correct reference split over several files,
  copy it to `starter/` and plant 5–8 independent bugs. Describe each one as
  a user's bug report, plus a section on how the code is supposed to work.
- **drift:** the starter uses an older API or edition; the prompt names the
  newer feature to adopt (a Rust release, an edition change, a crate's new
  major version). Set `date` to when that feature became stable.
- **unsafe:** set `needs_miri` and `allow_unsafe`. Tests should exercise drop
  order, zero-sized types, panics during clone or drop, and aliasing, so
  Miri finds the undefined behaviour a sloppy answer has.

## Reviewing a task

Every task needs a second person to review it before it counts. As a
reviewer, read the prompt first and try to solve the task without looking
at the reference. Then check that every assertion in the tests follows from
the prompt, and that the reference is code you would accept in a real
project.

## Rules

- **Original work only.** No Advent of Code, LeetCode or other sources whose
  terms forbid redistribution. Freely licensed material (Exercism, Rustlings)
  goes only in the `warmup` category, credited in `source`.
- **No AI-written pull request descriptions or launch posts.** Write in your
  own words.
- Every task gets a second reviewer before it counts. Review someone else's
  task if you can.

## Grader changes

Run `cargo test` and `cargo clippy --all-targets` in `grader/`. Changes to the
Clippy lint list, toolchain versions or grading steps change the benchmark
version; say so in the pull request.
