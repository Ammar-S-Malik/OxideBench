# Rust Task Design and Grading/Sandboxing Tooling for a Rust LLM Leaderboard

## Which task categories discriminate between models, and where do models fail on Rust (CRUST-Bench, RustEvo, Rust-SWE-bench, error studies)?

### Takeaway
Published work agrees that models fail mostly at **compile time** in Rust: type mismatches, ownership/borrowing and lifetime violations, trait bounds and missing imports. They also fail on **API drift**, and in multi-file work on **repository-level name, scope and path resolution**. Frontier models solve only a small share of realistic multi-file Rust tasks, which leaves room to separate models. Categories that test ownership, lifetimes, traits, crate/edition drift and real-repo fixes should discriminate best. Trivial algorithmic tasks will likely saturate.

### Cited Findings
- **CRUST-Bench (C to safe Rust, COLM 2025):** 100 C repositories, each with a hand-written Rust interface and tests. The best model, o1, solved only 15 tasks single-shot. The most common errors were type mismatches and ownership/borrowing violations — [arXiv 2504.15254](https://arxiv.org/abs/2504.15254)
- CRUST-Bench projects average about 958 LOC. The best approaches, with iterative repair, succeed on only about a third of tasks. Incomplete code (unimplemented functions, often from token limits) is a further failure mode — [CRUST-Bench blog](https://crust-bench.github.io/blog). The blog says 8 models were evaluated, while the arXiv version lists 12 — [arXiv HTML v3](https://arxiv.org/html/2504.15254v3).
- **RustEvo² (API evolution):** 588 API changes (380 from std, 208 from 15 third-party crates) turned into tasks. They fall into four categories: Stabilizations, Signature Changes, Behavioral Changes and Deprecations, covering Rust 1.71.0 to 1.84.0. The authors argue static benchmarks go stale. They find that RAG over change documentation helps. Data is Apache-2.0 on Hugging Face — [arXiv 2503.16922](https://arxiv.org/abs/2503.16922v1); [HF dataset README](https://huggingface.co/datasets/SYSUSELab/RustEvo2/blob/main/README.md)
- **Rust-SWE-bench (ICSE 2026):** 500 real issue-resolution tasks from 34 popular Rust repos, built on the SWE-bench and SWE-bench Verified protocol. OpenHands with Claude Sonnet 3.7 resolved 21.2%. The authors' RustForger agent reached 28.6%. Agents struggle with naming, scoping and path resolution, and issue reproduction is critical — [arXiv 2602.22764](https://arxiv.org/abs/2602.22764?context=cs); [ICSE 2026 page](https://conf.researchr.org/details/icse-2026/icse-2026-research-track/67/Evaluating-and-Improving-Automated-Repository-Level-Rust-Issue-Resolution-with-LLM-ba)
- **Error taxonomy (arXiv 2608.00661, "Unreliable in Practice?"):** In Rust, 16.7% of errors were "ownership and lifetime" and 6.1% were "trait/type bound". Missing imports were 20.5% of Rust compile errors, against 8.1% in Java. These figures come from a search snippet and were not verified against the full paper — [arXiv 2608.00661](https://arxiv.org/pdf/2608.00661)
- **RustRepoTrans (repo-level translation to Rust):** Compilation errors made up 92.3% of failures, which the authors attribute to ownership and borrow-checker strictness. This figure is also from a search snippet — [arXiv 2411.13990](https://arxiv.org/pdf/2411.13990)
- **SafeTrans (C to Rust):** Compiler-guided repair fixed trait-implementation errors at about 58.7% and borrow-checker violations at about 74.2% on average. Open-weight models showed high rates of lifetime and borrow-conflict errors. These figures are from a search snippet — [arXiv 2505.10708](https://arxiv.org/pdf/2505.10708)
- **RustAssistant (Microsoft Research):** An LLM-plus-compiler loop fixed real-world compile errors from popular OSS repos with peak accuracy of about 74% (GPT-4). This supports "fix this compile error" as a category where scores depend on iterative feedback — [Microsoft Research](https://www.microsoft.com/en-us/research/publication/rustassistant-using-llms-to-fix-compilation-errors-in-rust-code/); [arXiv 2308.05177](https://arxiv.org/pdf/2308.05177)
- **Edition-change material (2021 to 2024), each a source of "edition drift" tasks:** The 2024 edition stabilized in Rust 1.85.0 on 2025-02-20 — [Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html). The specific 2024 changes below were summarized by the fetch tool's model and not confirmed from the chapter pages. Verify them in the guide's sub-chapters before writing tasks.
  - RPIT lifetime capture and the `use<..>` precise-capturing syntax
  - `unsafe extern` blocks and `#[unsafe(no_mangle)]`
  - `unsafe_op_in_unsafe_fn` warning by default
  - `static_mut_refs` denied
  - Tail-expression temporary scope and `if let` scope changes
  - `gen` reserved as a keyword
  - `std::env::set_var` and `remove_var` became `unsafe`
  - `Box<[T]>: IntoIterator`
  - The MSRV-aware Cargo resolver v3
  - rustfmt style edition 2024

### Inferences
- **Suggested category mix (weights are a design recommendation, not sourced):**
  - Ownership and borrowing, plus lifetimes (about 20%)
  - Traits, generics and associated types / GATs (about 15%)
  - Async/tokio: `Send` bounds across `.await`, `Pin`, cancellation (about 10%)
  - Unsafe code soundness, graded by Miri (about 10%)
  - Macros: `macro_rules!` and proc macros (about 10%)
  - Compile-error repair given rustc output (about 10%)
  - API and edition drift: 2021 to 2024, crate semver bumps (about 10%)
  - Multi-file refactoring or issue-fix in a small realistic crate (about 15%)
- Idiom (Clippy) and performance work best as secondary scores, not pass/fail categories.
- Because so many failures happen at compile time, report "compiles" and "tests pass" separately. A compile-rate metric alone already separates models.
- RustEvo² shows API-drift tasks must be pinned to a specific toolchain and crate version. Otherwise the task meaning shifts as Rust releases every 6 weeks.
- Rust-SWE-bench numbers (21 to 29% with Sonnet 3.7) suggest repo-level tasks will not saturate quickly. Newer late-2026 models will score higher, and no 2026 numbers were found.
- Allowing compiler-feedback iterations (agentic mode) changes rankings: RustAssistant and SafeTrans show large repair gains. Run two tracks, single-shot and agentic with N compile/test attempts, or fix one protocol clearly.

### Gaps
- Per-model pass rates for CRUST-Bench, RustEvo² and Rust-SWE-bench on late-2026 frontier models were not found.
- The exact numbers from arXiv 2608.00661, RustRepoTrans and SafeTrans come from search snippets and need checking against the full papers.
- No paper found specifically measured async/tokio, `Pin` or proc-macro failure rates for LLMs. Evidence for those categories is inferred, not measured.
- Current stable Rust version as of December 2026 was not verified. Look it up at release time (about 1.92 or later is expected, but that is unverified).

## Grading tools: nextest, Miri, Clippy, rustfmt, mutation and property tests, performance measurement

### Takeaway
- **Tests:** Use `cargo nextest` with per-test timeouts and JUnit output.
- **Unsafe-code tasks:** Use `cargo miri test` (or `cargo miri nextest run`) on a pinned nightly with isolation kept on.
- **Clippy:** Score idiom with the default groups (correctness, suspicious, complexity, perf, style) plus a cherry-picked list from pedantic, never whole restriction or nursery.
- **Formatting:** `cargo fmt --check` is a cheap binary signal.
- **Test strength:** Use cargo-mutants (run by maintainers against reference solutions) and proptest.
- **Performance:** Gungraun (formerly iai-callgrind) instruction counts are more reproducible in shared sandboxes than criterion's wall-clock timings.

### Cited Findings
**Miri**
- What it catches:
  - Out-of-bounds accesses and use-after-free
  - Uninitialized reads
  - Violated intrinsic preconditions
  - Misaligned accesses
  - Invalid values (for example a `bool` that is not 0 or 1)
  - Data races and some weak-memory effects
  - Leaks
  - Experimental Stacked Borrows and Tree Borrows aliasing violations

  Source: [Miri README](https://github.com/rust-lang/miri)
- Limits:
  - Most platform APIs are unimplemented and there is no networking.
  - Windows support is weaker, so use a Linux target.
  - Running many seeds is slow.
  - It explores one execution per seed.
  - It can show UB in a given run but cannot prove soundness.

  Source: [Miri README](https://github.com/rust-lang/miri)
- Install and run:
  - Nightly only: `rustup +nightly component add miri`.
  - Commands: `cargo miri test`, `cargo miri nextest run` (one process per test, all failures shown, no detection of races between tests) and `cargo miri setup` for CI.

  Source: [Miri README](https://github.com/rust-lang/miri)
- Flags, passed through `MIRIFLAGS`:
  - Isolation is on by default for determinism. `-Zmiri-disable-isolation` gives access to the host environment, filesystem and randomness.
  - `-Zmiri-seed=N`
  - `-Zmiri-many-seeds=0..64`
  - `-Zmiri-strict-provenance`
  - `-Zmiri-tree-borrows`
  - `-Zmiri-ignore-leaks`
  - The README marks `-Zmiri-disable-stacked-borrows` and `-Zmiri-disable-validation` as unsound.

  Source: [Miri README](https://github.com/rust-lang/miri)

**Clippy**
- Group advice:
  - **correctness:** deny by default; "free of false positives".
  - **style:** warn by default; the most opinionated group, and `#[allow]` is fine where you disagree.
  - **perf:** "recommended" to apply.
  - **pedantic:** expect to `#[allow]` "generously" and intentional false positives.
  - **restriction** and **nursery:** "**not** recommended to enable the whole group"; nursery lints are "buggy or need more work".
  - **cargo:** only relevant for publishing.

  Source: [Clippy lint docs](https://doc.rust-lang.org/clippy/lints.html)

**cargo-nextest**
- Config lives in `.config/nextest.toml`. Example: `slow-timeout = { period = "30s", terminate-after = 4, grace-period = "10s" }`. On Unix, nextest sends SIGTERM to the process group, then SIGKILL after the grace period. On Windows it kills immediately.
- Also available: `global-timeout`, per-test overrides via filtersets, and `on-timeout = "pass"` for fuzz-style tests.
- JUnit output is documented on a separate Integrations page. Its config syntax was not fetched.

Source: [nextest slow tests docs](https://nexte.st/docs/features/slow-tests/)

**cargo-mutants and Gungraun**
- cargo-mutants is a mutation-testing tool that finds places where "bugs can be inserted without causing any tests to fail" — [mutants.rs](https://mutants.rs/)
- Gungraun is the successor to iai-callgrind. It uses Valgrind Callgrind, Cachegrind, DHAT and Linux perf for high-precision benchmarking. Setup code is excluded from metrics, and benchmarks run via `cargo bench` with a separate `gungraun-runner` binary — [Gungraun docs](https://gungraun.github.io/gungraun/latest/html/comparison/iai.html); [docs.rs gungraun](https://docs.rs/crate/gungraun/)

### Inferences
- **Grading pipeline per task (recommended):**
  1. `cargo build --offline --locked`, which records the compile pass/fail and the rustc error codes.
  2. `cargo nextest run --profile ci`, with JUnit output, and the hidden test suite copied in after generation.
  3. Unsafe tasks only: `MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-many-seeds=0..8" cargo +nightly-YYYY-MM-DD miri nextest run`.
  4. `cargo clippy --all-targets -- -W clippy::all` plus about 10 to 20 chosen pedantic lints. Count warnings per 100 LOC, or a pass/fail "zero warnings" check.
  5. `cargo fmt --check`.
- **Make the correctness score binary on hidden tests.** Clippy, rustfmt and performance should be secondary weighted scores, so idiom noise does not swamp correctness.
- **Miri is slow.** Keep Miri-graded tasks small, use short inputs (for example `cfg(miri)`-reduced iteration counts in tests) and set a generous separate timeout. Keep isolation on, which also blocks I/O from the solution.
- **Use cargo-mutants offline on reference solutions to harden hidden tests.** Any "missed" mutant marks a gap a wrong model solution could slip through. Add proptest-based tests for algorithmic tasks. Mutation testing per model submission is too costly.
- **Do not use criterion wall-clock timings for ranking in shared and noisy containers.** Instruction counts from Gungraun are deterministic enough. Valgrind must be in the image, and Valgrind under gVisor may not work, so test it. Make performance an optional tier compared against a reference solution's instruction count, for example pass if at most 1.5x the reference.

### Gaps
- The nextest JUnit config (`[profile.ci.junit] path = "junit.xml"`) comes from memory and was not fetched. Verify it at nexte.st/docs/machine-readable/junit.
- cargo-mutants outcome categories (caught, missed, unviable, timeout) and nextest integration were not confirmed from the fetched page.
- Whether Valgrind works under gVisor runsc was not researched.
- No source evaluated which pedantic lints have low false-positive rates. The cherry-picked list must be built empirically by running Clippy on reference solutions.

## Toolchain pinning and offline dependencies

### Takeaway
Pin stable and a dated nightly (for Miri) in `rust-toolchain.toml` or in the Docker image. Pre-vendor every allowed crate (tokio, serde and so on) with `cargo vendor --locked` into the image, and build with `--frozen` (which is `--locked` plus `--offline`), so grading never touches the network.

### Cited Findings
- `cargo vendor` copies all crates.io and git dependencies into a directory and prints the `[source]` config to put in `.cargo/config.toml`. The usual form is `[source.crates-io] replace-with = "vendored-sources"` and `[source.vendored-sources] directory = "vendor"`. `--locked` errors if `Cargo.lock` is missing or would change. `--versioned-dirs` versions every directory. `--offline` "Prevents Cargo from accessing the network for any reason" (config `net.offline`). `--frozen` equals `--locked` plus `--offline` — [cargo vendor docs](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html)
- Miri is nightly-only and installed as the `miri` rustup component on nightly — [Miri README](https://github.com/rust-lang/miri)
- The 2024 edition requires Rust 1.85 or later, and Cargo resolver 3 is the default in the 2024 edition (per the fetch tool's model summary, unverified) — [Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

### Inferences
- **Build one "workspace template" crate per benchmark version** whose `Cargo.toml` lists every allowed dependency at an exact version. Run `cargo vendor --locked --versioned-dirs` and bake `vendor/` plus `.cargo/config.toml` into the image. Every task uses a copy of the template's `Cargo.lock`.
- **Restrict model dependency choices.** If a model edits `Cargo.toml` to add an unvendored crate, the build fails offline. Treat that as a task failure and tell models which crates are allowed.
- **Pin nightly by date for Miri** (for example `nightly-2026-12-01`) and preinstall `miri` and `rust-src`. Run `cargo miri setup` at image build, because Miri builds its own sysroot and must not need the network at grading time.
- **Version the leaderboard by toolchain.** Re-baseline reference solutions when bumping, because new Clippy lints and edition changes shift scores.

### Gaps
- The exact current stable and nightly versions for December 2026 were not looked up.
- Whether `cargo miri setup` output can be fully cached in the image for offline use was not confirmed. It is expected to work, but verify.

## Sandboxing untrusted model-generated Rust code

### Takeaway
Compiling Rust runs untrusted code: `build.rs` and proc macros execute on the host at compile time. Treat both **build and test** as untrusted. Run each in a fresh container:
- `--network none`
- Read-only root filesystem with a writable tmpfs or work dir
- Memory, CPU and pids limits
- A wall-clock timeout
- A non-root user
- gVisor (runsc) or microVMs when running at scale or with adversarial models

### Cited Findings
- **Inspect AI:** built-in `docker` and `local` sandboxes; `k8s`, `daytona`, `modal`, `proxmox`, `vagrant` and `openshell` via packages.
  - It recommends `network_mode: none` unless networking is needed.
  - Limits are set per container (`cpus`, `mem_limit`), plus `max_sandboxes` and `max_subprocesses`.
  - Each sample gets its own sandbox.
  - `exec()` takes a timeout and raises `SandboxTimeoutError`.
  - Output can be silently front-truncated (10MB `exec` limit).
  - Docker shares the host kernel: it is "a good fit for standard low-risk evaluations", while higher risk calls for Kubernetes with gVisor or VM providers.
  - Don't rely on a non-root user, and don't mount secrets or home directories.

  Source: [Inspect sandboxing docs](https://inspect.aisi.org.uk/sandboxing.html)
- **SWE-bench harness:** Docker images in 3 layers (base, environment, instance) with a `--cache_level` option. Instance-level caching needs about 2,000GB, and at least 120GB is needed in any case. It recommends 16GB RAM and 8+ cores, with workers below `min(0.75*cpu_count, 24)`. It has a `--timeout` per instance and can run on Modal or via sb-cli on AWS. The docs do not describe network restrictions — [SWE-bench harness reference](https://www.swebench.com/SWE-bench/reference/harness/)
- **Harbor (Terminal-Bench harness):** Apache-2.0, Python (pip/uv). It runs locally in Docker or on cloud sandboxes (Daytona, Modal and others) via `--env`. It evaluates agents such as Claude Code, OpenHands and Codex CLI, and has a dataset registry (for example `terminal-bench@2.0`, SWE-Bench, Aider Polyglot) — [Harbor GitHub](https://github.com/harbor-framework/harbor); [search summary of README](https://pypi.org/project/harbor/0.6.1/)
- **MultiPL-E:** runs generated code in its `ghcr.io/nuprl/multipl-e-evaluation` container with `--network none`, and warns that generated code could damage the host — [MultiPL-E GitHub](https://github.com/nuprl/MultiPL-E)
- **gVisor:** run `sudo runsc install` to register the runtime in Docker's `daemon.json`, then `docker run --runtime=runsc ...`. "Many docker options are compatible"; test your flags — [gVisor Docker quick start](https://gvisor.dev/docs/user_guide/quick_start/docker/)
- **Docker resource flags:** `--memory` (minimum 6m), `--memory-swap` (set equal to `--memory` to disable swap) and `--cpus`. Don't use `--oom-kill-disable` without `-m` — [Docker resource constraints](https://docs.docker.com/engine/containers/resource_constraints/)

### Inferences
- **Recommended container command per grading step:**
  ```
  docker run --rm --network none --read-only \
    --tmpfs /tmp:rw,size=512m \
    -v <task-workdir>:/work:rw \
    --memory 4g --memory-swap 4g --cpus 2 --pids-limit 256 \
    --user 1000:1000 --cap-drop ALL \
    --security-opt no-new-privileges \
    [--runtime=runsc] \
    image timeout 300 cargo ...
  ```
  `--pids-limit`, `--cap-drop` and `no-new-privileges` are standard Docker flags that were not fetched in this session. `CARGO_TARGET_DIR` should be on the writable volume.
- **Split build and test into separate time budgets** (for example 300s build, 120s tests, 600s Miri). Cap output size, and collect results via files (JUnit XML), not stdout, given Inspect's truncation warning.
- **Never let the model's process see API keys.** In agentic mode the model's shell runs inside the sandbox, and the harness holds credentials outside it.
- **Choose a tier by scale.** For a hobby or small leaderboard on one host, Docker plus `--network none` plus limits is the common practice (MultiPL-E, Inspect default). Add gVisor for defense in depth. Use Firecracker-based providers (Modal, Daytona, E2B) to scale out.

### Gaps
- Firecracker specifics and LiveCodeBench's execution sandbox were not researched. LiveCodeBench is believed to use local subprocess execution with timeouts, but this is unverified.
- Terminal-Bench/Harbor task-format details (`task.toml`, `tests/test.sh`, reward file) were not on the fetched README page. See harborframework.com docs.
- gVisor performance overhead for heavy `cargo build` workloads was not measured in any source found.

## Licensing of task sources

### Takeaway
Exercism (rust track and problem-specifications) and Rustlings are MIT, and Rust by Example is MIT/Apache-2.0, so all are reusable with attribution. Advent of Code explicitly forbids copying puzzle text or inputs, and its author asks that puzzles not be used for AI. LeetCode should be treated as non-redistributable. All of the permissive sources are heavily present in training data, so original handwritten tasks (optionally inspired by them) are better for contamination resistance.

### Cited Findings
- **exercism/rust:** MIT License, © 2021 Exercism — [LICENSE](https://github.com/exercism/rust/blob/main/LICENSE)
- **exercism/problem-specifications:** MIT. Canonical data may be used "manually or extracted by a program", and test cases have immutable UUIDs — [problem-specifications](https://github.com/exercism/problem-specifications)
- **Rustlings:** MIT (repository-wide; no separate exercise license stated) — [rustlings](https://github.com/rust-lang/rustlings)
- **Rust by Example:** dual Apache-2.0 / MIT — [rust-by-example](https://github.com/rust-lang/rust-by-example)
- **Advent of Code:** "free to use, not free to copy". Repositories shouldn't include puzzle text or inputs. On using AI, the site says puzzles are designed for humans and asks people not to use AI to solve them — [AoC About](https://adventofcode.com/2025/about)
- **RustEvo² dataset:** Apache-2.0 — [HF README](https://huggingface.co/datasets/SYSUSELab/RustEvo2/blob/main/README.md)
- **OpenAI simple-evals:** MIT, and deprecated or frozen as of July 2025. Its license does not necessarily cover the upstream datasets — [simple-evals](https://github.com/openai/simple-evals)
- **MultiPL-E:** translates HumanEval and MBPP into 18 languages including Rust. Its license was not visible in the fetched page text — [MultiPL-E](https://github.com/nuprl/MultiPL-E)

### Inferences
- **Exercism, Rustlings and RBE can be legally reused** with MIT notice retention, but they are near-certainly in every model's training data. Use them at most for a small "sanity/calibration" tier.
- **The main ranking set should be original, private or held-out tasks**, plus a rotating set refreshed per release, modeled on RustEvo²'s "evolving" approach. This guards against contamination and saturation.
- **Do not include AoC or LeetCode text.** Paraphrasing their problems is also risky legally and ethically.

### Gaps
- The licenses of HumanEval (believed MIT, openai/human-eval), MBPP (believed CC-BY-4.0) and MultiPL-E itself (believed BSD-3 or MIT) were not verified in this session.
- LeetCode's terms of service were not fetched.

## Existing open harnesses: reuse vs build

### Takeaway
**Inspect AI** is the strongest base: Python, many model providers, built-in Docker/k8s and cloud sandboxes, per-sample sandboxes, scorers and agent support. **Harbor** suits agentic, terminal-style tasks (Apache-2.0, Docker plus cloud sandboxes, CLI agents such as Claude Code and Codex). MultiPL-E and bigcode-evaluation-harness are completion-style (HumanEval-like), and simple-evals is frozen. A thin custom Rust grader (a shell script producing JSON) wrapped as an Inspect scorer or a Harbor task verifier is the likely best path.

### Cited Findings
- **Inspect AI:**
  - Sandboxes: docker and local built in; k8s, daytona, modal, proxmox, vagrant via extensions.
  - Per-sample sandboxes, `exec()` with timeouts, and `max_sandboxes` concurrency control.

  Source: [Inspect sandboxing](https://inspect.aisi.org.uk/sandboxing.html)
- **Harbor:**
  - Apache-2.0, Python package (`pip install harbor`).
  - Docker locally; Daytona, Modal and other cloud environments.
  - Evaluates Claude Code, OpenHands and Codex CLI, with models given as `provider/model`.
  - Official harness for Terminal-Bench 2.0, with a dataset registry that includes SWE-Bench and Aider Polyglot.

  Source: [Harbor](https://github.com/harbor-framework/harbor)
- **MultiPL-E:** HumanEval and MBPP translated to 18 languages including Rust (`--lang rs`). It needs a GPU for local generation and runs code in a Docker/Podman evaluation container with `--network none` — [MultiPL-E](https://github.com/nuprl/MultiPL-E)
- **OpenAI simple-evals:** MIT, deprecated July 2025, accepting no new evals — [simple-evals](https://github.com/openai/simple-evals)
- **SWE-bench harness:** Docker-layered images per repo and instance, and Modal support. Rust-SWE-bench reuses this workflow — [SWE-bench harness](https://www.swebench.com/SWE-bench/reference/harness/); [Rust-SWE-bench](https://arxiv.org/abs/2602.22764?context=cs)

### Inferences
- **Comparison table** (only cells cited above are sourced; others are marked unverified):

| Harness | Language | Sandbox | Multi-provider | License | Fit |
|---|---|---|---|---|---|
| Inspect AI | Python | Docker, local, k8s, Modal, Daytona and more | Yes (many API providers) | MIT (unverified here) | Best general base; write a Rust scorer |
| Harbor | Python | Docker, Daytona, Modal and more | Yes (provider/model; CLI agents) | Apache-2.0 | Best for agentic repo tasks |
| MultiPL-E | Python | Docker eval container, `--network none` | Mostly local/HF models | Unverified | Reuse its Rust HumanEval only as a contaminated baseline |
| bigcode-evaluation-harness | Python | Relies on MultiPL-E container for non-Python | HF models mainly | Apache-2.0 (unverified) | Poor fit for API models |
| lm-evaluation-harness | Python | No code-exec sandbox focus | Yes | MIT (unverified) | Poor fit |
| simple-evals | Python | None for Rust | OpenAI-centric | MIT | Frozen; don't build on it |

- **Recommended architecture:**
  - Tasks are stored as directories: `prompt.md`, a starter crate, hidden `tests/`, a reference solution, and `task.toml` with category, timeouts and whether Miri applies.
  - One Docker image holds the pinned stable and nightly toolchains, Miri, Clippy, rustfmt, nextest, the vendored crates and optionally Valgrind/Gungraun.
  - The grader script emits JSON: compile ok, tests passed/total, Miri ok, Clippy warnings, fmt ok, perf ratio.
  - Wrap it as an Inspect `Task` plus scorer for single-shot or agentic runs across providers. Optionally export the same tasks in Harbor format to evaluate CLI agents.

### Gaps
- The licenses of Inspect AI, lm-evaluation-harness and bigcode-evaluation-harness were not verified in this session. Check each repo's LICENSE file.
- No harness that natively ships Miri- or Clippy-based Rust scoring was found. That part needs to be built.
