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
   grader/target/release/oxb-grade check tasks/<category>/<id> --sandbox local
   ```

   `--sandbox local` runs code directly on your machine; that's fine for tasks
   you wrote. Use the default Docker sandbox for anything else.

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
