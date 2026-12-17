# OxideBench

**An open leaderboard of how well AI models write Rust.**

> Work in progress. There are no published results yet. The grader, the model
> harness and 102 tasks exist; more tasks and the results site
> come next. See [PLAN.md](PLAN.md) for the full plan.

Most coding benchmarks are Python. Rust is different: the borrow checker,
lifetimes, traits, `async` and `unsafe` are where models actually fail.
OxideBench grades model-written Rust only with Rust's own tools:

1. **Build** with `cargo build --frozen` (offline, exact lockfile)
2. **Hidden tests** with `cargo nextest`
3. **Miri** on tasks that use `unsafe`, to catch undefined behaviour
4. **Clippy**, default lints plus a published list of pedantic ones
5. **rustfmt**

No LLM judges. Every score can be reproduced with one command.

## Grade a solution

The grader, `oxb-grade`, runs each solution in a locked-down container: no
network, read-only filesystem, memory/CPU/process limits, no capabilities, and
the hidden tests mounted read-only.

```sh
# Build the grader and the grading image
cargo build --release --manifest-path grader/Cargo.toml
docker build -f image/Dockerfile -t oxidebench/grader:dev .

# Grade a solution crate against a task; prints JSON
grader/target/release/oxb-grade grade \
  --task tasks/ownership/bank-transfers \
  --solution path/to/solution-crate
```

The result includes pass/fail, rustc error codes, tests passed, Miri outcome,
Clippy warnings by lint, lines of code, `unsafe` use, and any tampering found
(editing tests, calling `process::exit`, sniffing for the test harness, adding
unapproved crates or build scripts, changing the crate's edition).

## Run a model

`oxb` sends each task to a model, reads the files out of its answer, and hands
them to `oxb-grade`. The model's code only ever runs inside the grader's
container; your API key stays in `oxb`.

```sh
cargo build --release --manifest-path harness/Cargo.toml

# Self-tests: the reference answers should score 100%, the starter code 0%
harness/target/release/oxb run --model reference
harness/target/release/oxb run --model starter

# A hosted model (free tiers work; the key is read from the environment)
export GROQ_API_KEY=...
harness/target/release/oxb run --model groq/<model-id>

# A model on your own machine via Ollama
harness/target/release/oxb run --model ollama/qwen2.5-coder:7b

# Supported providers and the key variable each reads
harness/target/release/oxb providers
```

Every model gets the same system prompt, task template and answer format
(`File: <path>` followed by the whole file). Results go to `runs/<model>/`:
the exact prompt, the raw answer, the files extracted from it, the graded
crate and one `result.json` per task, plus `summary.json` with the pass rate
and a 95% interval. Re-running the same command resumes where it stopped, and
a saved answer is never paid for twice.

## Tasks

Each task is a folder under `tasks/<category>/<id>/`:

```
task.toml     metadata: category, date, difficulty, Miri, allowed crates, canary
prompt.md     what the model is asked to do
starter/      the crate the model starts from
tests/        hidden tests, added only at grading time
reference/    a known-good solution
```

`oxb-grade check tasks/` verifies every task: well-formed, the reference passes
every step with no warnings, and the starter does not pass.

| Category | Tasks |
|---|---|
| Ownership and lifetimes | `zero-copy-tokenizer`, `bank-transfers`, `cow-normalize`, `split-borrows`, `rc-tree`, `cow-pipeline`, `vec-map`, `lru-cache`, `line-index`, `arena-tree`, `undo-history`, `event-hub`, `graph-clone`, `box-tree`, `edit-cursor` |
| Traits, generics, GATs | `monoid-fold`, `lending-iterator`, `typed-units`, `binary-codec`, `iter-ext`, `matrix-ops`, `handler-args`, `mini-serde`, `graph-traits`, `expr-visitor`, `reducer-store`, `type-map`, `typestate-request` |
| Async | `join-futures`, `oneshot-channel`, `fair-semaphore`, `watch-channel`, `broadcast-channel`, `mini-executor`, `notify` (std only); `bounded-fetch`, `retry-backoff`, `first-ok`, `buffered-map`, `kv-actor`, `single-flight` (tokio) |
| Unsafe + Miri | `ring-buffer`, `raw-vec`, `cursor-list`, `typed-arena`, `small-vec`, `rc-lite`, `grid-columns`, `bump-arena`, `slot-map`, `spsc-queue`, `cast-slice`, `aligned-buf`, `c-string-api` |
| Macros | `flags-macro`, `string-enum`, `json-macro`, `builder-macro`, `state-machine`, `bitfield-macro`, `enum-dispatch`, `cli-args-macro`, `html-macro`, `newtype-macro`, `query-macro`, `units-macro`, `router-macro` |
| Compile-error repair | `memo-cache`, `graph-borrows`, `config-lifetimes`, `dyn-shapes`, `task-board`, `event-bus`, `generic-stats`, `inventory-borrows`, `worker-pool`, `parser-lifetimes`, `plugin-registry`, `async-jobs`, `numeric-stats` |
| Multi-file bug fix | `order-pipeline`, `inventory-ledger`, `csv-stats`, `rate-limiter`, `markdown-toc`, `url-router`, `ledger-import`, `json-pointer`, `cron-schedule`, `stack-vm`, `mini-template` |
| API and edition drift | `edition-2024-port`, `async-closures`, `rpitit-port`, `edition-2024-unsafe`, `trait-upcasting`, `disjoint-mut`, `lazy-globals`, `fixed-size-apis`, `dyn-async-trait`, `precise-capturing`, `edition-2024-macros` |

Tasks are original. Each carries a canary string so its appearance in training
data can be detected. **Please don't train models on this repository's tasks.**

## Contributing

New tasks are very welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Code: MIT or Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)). Tasks: CC BY 4.0
([tasks/LICENSE](tasks/LICENSE)).
