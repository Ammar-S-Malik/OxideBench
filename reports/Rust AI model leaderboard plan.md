# Let rustc, Miri and Clippy judge LLMs

A credible, continuously updated Rust leaderboard for AI models is buildable by one or two people in a few months, and a launch run fits a hobby budget. You need about **200–400 original, human-verified Rust tasks** plus a private held-out split, a pinned and offline Docker grader (`cargo build`, `cargo nextest`, `cargo miri`, `cargo clippy`, `cargo fmt`), a thin Inspect AI scorer around it, and **at least three runs per model** reported with confidence intervals. Pricing collected in December 2026 puts a **19-model × 200-task × 3-run launch at about $1,400 with batch discounts (about $2,360 at list prices)**, or $1,800–3,100 with a 30% contingency. The gap is real. Existing Rust benchmarks grade only with `cargo build` and `cargo test`, and the best-known general boards are saturated (DevQualityEval's Rust top score is 99.77%) or stale (Aider's leaderboard was last updated November 2025). No board found scores Miri-detected undefined behaviour or Clippy idiom. Two December 2026 facts shape the design. **Claude models on API version 2026-10-21 reject temperature, top_p and top_k**, so deterministic sampling is impossible and repeated runs are mandatory. And **Opus 5.5 defaults to medium effort**, so effort must be set explicitly on every row. Reaching 1k+ GitHub stars is a top-tier outcome for a benchmark repo: most sit between 200 and 2,000 stars. The evidence points to three drivers: a runnable harness people can clone, an arXiv-style write-up, and becoming the fastest trustworthy source of a Rust score after each frontier release.

## No live board grades Rust beyond "it compiles and tests pass"

The field splits into three designs, and each fails a Rust audience differently. Function-level single-shot sets such as MultiPL-E's Rust translation of HumanEval's 164 problems are saturated and contaminated ([arXiv 2208.08227](https://arxiv.org/pdf/2208.08227)). Repo-level sets are realistic but costly. **Rust-SWE-bench** offers 500 issue-resolution tasks from 34 repositories. OpenHands with Claude 3.7 Sonnet resolved only 21.2%, and 43.7% of errors came from repository-wide structure comprehension ([arXiv 2602.22764](https://arxiv.org/abs/2602.22764)). Its repo has just 19 stars, so it has no public-facing leaderboard presence ([GitHub API](https://api.github.com/search/repositories?q=rust%20swe-bench&sort=stars)). The middle ground is **Aider Polyglot**: 225 Exercism exercises, 30 of them Rust, with one retry after test feedback ([aider.chat](https://aider.chat/2024/12/21/polyglot.html); [Epoch AI](https://epoch.ai/benchmarks/aider-polyglot)). Reddit users still point to it as the Rust reference ([r/LocalLLaMA mirror](https://reddit.birdcat.cafe/r/LocalLLaMA/comments/1jv14ff/anyone_use_a_local_model_for_rust_coding)), but 30 tasks give a 95% interval of roughly ±18 points, and its last update was 2025-11-20 ([Aider leaderboards](https://aider.chat/docs/leaderboards/)).

The Rust-specific research benchmarks share one grading recipe. CRUST-Bench (100 C-to-safe-Rust projects), RustEvo² (588 API-evolution tasks) and Rust-SWE-bench all score with `cargo build` plus `cargo test` ([arXiv 2504.15254](https://arxiv.org/html/2504.15254v3); [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)). The public boards are thin. DevQualityEval ranked 123 models on Rust, but its scoring weights are proprietary and its top score is 99.77% ([Symflower](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/)). Gusanidas/rust-bench only checks compilation ([rust-bench](https://gh.r-mj.com/Gusanidas/rust-bench)). Limbochat covers Go and Rust with strict unit tests ([limbochat](https://limbochat.pages.dev/benchmark)). The opening is a board that treats **Miri-detected UB, Clippy cleanliness, `unsafe` usage and borrow-checker failures as first-class, separately reported signals**. These are the things Rust developers care about and that pass/fail boards ignore.

Saturation sets the difficulty target. Aider retired its Python benchmark once top scores passed 80% and designed Polyglot so the best model would land between 5% and 50% ([aider.chat](https://aider.chat/2024/12/21/polyglot.html)). Aim for a **launch-day top score of about 30–60%**, and retire or refresh the set past 80%.

## Three runs, two tracks and a private split make the numbers defensible

### Contamination needs date-stamping plus a held-out set

Public, static coding sets go stale within one to two years. In February 2026 OpenAI stopped reporting SWE-bench Verified. Every frontier model it tested could reproduce gold patches or verbatim problem details for some tasks, and GPT-5.2 solved 31 "nearly impossible" tasks, apparently from memorized release notes ([OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)). Two defenses are cheap and proven. LiveCodeBench date-stamps every problem and scores a model only on problems released after its cutoff, which exposed a "stark drop" for several models ([arXiv 2403.07974](https://arxiv.org/html/2403.07974v2)). RustEvo² builds tasks from new Rust API changes, and the cutoff effect is large: **56.1% Pass@1 on pre-cutoff APIs versus 32.5% post-cutoff** ([arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)).

The recipe for a volunteer project follows from this. Date-stamp each task by its source: a crate release, a stable API from Rust's six-week release train, or a new issue. Offer a "post-cutoff only" filter. Keep **20–30% of tasks private**, run them only by maintainers, and publish the public-versus-private gap as a contamination signal. OpenAI recommends exactly this pairing of private, password-protected data with canary strings ([OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)). In agentic mode, block or log crates.io and GitHub lookups. In ProgramBench, up to 36% of strong-model runs with internet access were flagged for fetching source code ([Snorkel](https://snorkel.ai/blog/benchtalks-john-yang-programbench/)). One open question: no evidence was found on whether labs actually filter canary strings.

### Sampling noise forces repeated runs and rank bands

Single runs mislead. Across 10 independent SWE-bench Verified runs, single-run pass@1 swung by **2.2–6.0 points** depending on which run was picked ([arXiv 2602.07150](https://arxiv.org/html/2602.07150v1)). In Anthropic's Terminal-Bench tests, infrastructure resources alone moved scores by 6 points, and Anthropic advises skepticism toward gaps under 3 points ([Anthropic](https://www.anthropic.com/engineering/infrastructure-noise)). Scaffold choice moved SWE-bench scores by up to 11–15 points ([Epoch AI](https://epoch.ai/gradient-updates/why-benchmarking-is-hard)). For Claude, repeated runs are now required rather than optional. On API version 2026-10-21, `temperature`, `top_p` and `top_k` return HTTP 400 on every Claude model, and extended thinking is controlled through adaptive thinking plus `output_config.effort` (low/medium/high/xhigh/max) (Anthropic API reference, coordinator-verified). No temperature-0 run exists to fall back on, so pass@1 must be estimated as the mean over several runs.

Plain binomial arithmetic at p≈0.5 shows what task count buys:

| Tasks | 95% CI half-width |
|---|---|
| 100 | ±9.8 pts |
| 200 | ±6.9 pts |
| 300 | ±5.7 pts |
| 500 | ±4.4 pts |
| 1,000 | ±3.1 pts |

Paired comparisons on the same tasks tighten these considerably. Following Miller's guidance, publish standard errors with task and cluster counts, cluster by source crate (clustered SEs ran up to about 3x naive ones), and compare models with paired differences ([arXiv 2411.00640](https://arxiv.org/pdf/2411.00640)). On the page, show **bootstrap 95% CIs from at least 3 runs**, and present overlapping models as tied rank bands rather than a strict order. Fix CPU and RAM limits and publish them. Retry infrastructure errors (API 5xx, network) without counting them. Count refusals, empty output and truncation as failures, and publish their rates per model.

### Report single-shot and compiler-feedback repair as separate tracks

Compiler feedback reshapes Rust scores more than in most languages, because most failures happen at compile time. CRUST-Bench shows the size of the effect (build% / test%):

| Model | Single-shot | Compiler repair, 3 rounds | Test repair, 3 rounds |
|---|---|---|---|
| o3 | 35 / 19 | 68 / 31 | 63 / 48 |
| Claude Opus 4 | 43 / 22 | 78 / 29 | 65 / 40 |
| Claude 3.7 Sonnet | 26 / 13 | 54 / 23 | 49 / 32 |
| GPT-4o | 18 / 7 | 52 / 18 | 42 / 22 |

Source: [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3).

Three rounds of rustc feedback roughly double build rates, and **the ranking flips**: Opus 4 leads single-shot tests, while o3 leads both repair modes. A full SWE-agent scaffold (32%) added nothing over a plain test-repair loop for Claude 3.7. That argues for a simple, controlled loop rather than a heavyweight agent. Microsoft's RustAssistant reached about 74% on real compile errors with an LLM-plus-compiler loop ([Microsoft Research](https://www.microsoft.com/en-us/research/publication/rustassistant-using-llms-to-fix-compilation-errors-in-rust-code/)). Run **Track A: single-shot pass@1** and **Track B: up to 3 repair rounds** with rustc/cargo diagnostics and failing test names, but not test source. Report build rate, test pass rate and rounds-to-success separately. Withholding test code matters: in CRUST-Bench, test repair lowered build rates by 5–20 points for most models, a hint of overfitting to the tests.

### Effort is a model setting, not a free parameter

Fairness means one system prompt, one task prompt and one token cap for all models. CRUST-Bench lists output truncation as a major failure class, and its agent scored 14% at a $1 budget, 32% at $2 and 21% at $4 ([arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)). Do not rely on vendor defaults. Opus 5.5 defaults to `medium`, so a default-effort run would understate it next to models that default higher. **Set effort explicitly and make it part of the row ID**, for example "Opus 5.5 (high)". Optionally add a second row per model at a lower effort. Record each vendor's native setting. OpenRouter offers one unified `reasoning` setting, but it maps differently per provider: some providers take effort levels, others token budgets ([OpenRouter](https://openrouter.ai/docs/use-cases/reasoning-tokens)). "Uniform effort" is therefore not uniform compute.

## Original tasks, a five-stage grader and a locked-down sandbox

### Task mix should target where models actually break

Published failure studies agree on where models break. Type mismatches and ownership/borrowing errors dominate CRUST-Bench ([arXiv 2504.15254](https://arxiv.org/abs/2504.15254)). Rust-SWE-bench agents struggle with naming, scoping and path resolution ([arXiv 2602.22764](https://arxiv.org/abs/2602.22764)). RustEvo² shows behavioural API changes (38.0%) and deprecations (40.4%) are far harder than stabilizations (65.8%) ([arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)). A reasonable launch mix is about **20% ownership/lifetimes, 15% traits/generics/GATs, 15% multi-file refactor or issue fix, and 10% each for async/tokio, Miri-graded unsafe, macros, compile-error repair and API/edition drift**. These weights are a design judgment. No study measured LLM failure rates on async, `Pin` or proc macros, so validate those categories with a pilot. The 2024 edition, stable since Rust 1.85 on 2025-02-20, supplies drift material such as RPIT lifetime capture, `unsafe extern` and `set_var` becoming `unsafe` ([Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)). Confirm each item against the guide's sub-chapters before turning it into a task.

### Licensing pushes toward handwritten tasks

Permissive sources are legally reusable but near-certainly memorized. Exercism's Rust track and problem-specifications are MIT ([exercism/rust](https://github.com/exercism/rust/blob/main/LICENSE); [problem-specifications](https://github.com/exercism/problem-specifications)). Rustlings is MIT ([rustlings](https://github.com/rust-lang/rustlings)), Rust by Example is MIT/Apache-2.0 ([rust-by-example](https://github.com/rust-lang/rust-by-example)), and the RustEvo² dataset is Apache-2.0 ([HF](https://huggingface.co/datasets/SYSUSELab/RustEvo2/blob/main/README.md)). Use these only for a small calibration tier. **Advent of Code is off-limits.** Its terms forbid redistributing puzzle text or inputs, and the site asks people not to use AI on its puzzles ([AoC About](https://adventofcode.com/2025/about)). Treat LeetCode as non-redistributable too. The main ranking set must be original. A good license choice is MIT/Apache-2.0 for code and an explicit dataset license for tasks, but that is a recommendation rather than a sourced finding.

### The grading pipeline adds Rust-native signals as secondary gates

Each submission runs through five stages inside a container:

1. **Build:** `cargo build --frozen` (equal to `--locked --offline`). It records pass/fail and rustc error codes ([cargo vendor docs](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html)).
2. **Hidden tests:** `cargo nextest run`, with per-test slow-timeouts and process-group termination ([nextest](https://nexte.st/docs/features/slow-tests/)).
3. **Miri (unsafe tasks only):** `cargo +nightly-DATE miri nextest run` with `-Zmiri-strict-provenance` and a small `-Zmiri-many-seeds` range, isolation left on. Miri detects out-of-bounds access, use-after-free, uninitialized reads, invalid values, data races and Stacked/Tree Borrows violations. It explores one execution per seed, so it can show UB but cannot prove soundness ([Miri](https://github.com/rust-lang/miri)).
4. **Clippy:** the default groups plus a curated, empirically tested slice of `pedantic`. The Clippy docs warn against enabling whole `restriction` or `nursery` groups ([Clippy lints](https://doc.rust-lang.org/clippy/lints.html)).
5. **Format:** `cargo fmt --check`.

Correctness stays binary on hidden tests. Clippy warnings per 100 lines of code, fmt status and optional performance are secondary columns, so idiom noise never swamps correctness. To harden tests before release, maintainers run cargo-mutants against reference solutions to find places where "bugs can be inserted without causing any tests to fail" ([mutants.rs](https://mutants.rs/)). A deterministic performance tier can compare Gungraun instruction counts with a reference solution ([Gungraun](https://gungraun.github.io/gungraun/latest/html/comparison/iai.html)). Avoid wall-clock benchmarks in noisy containers.

Task quality is the biggest hidden risk. **59.4% of audited hard SWE-bench Verified tasks were flawed** ([OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)), and about 30% of SWE-bench Pro was broken ([OpenAI](https://openai.com/index/separating-signal-from-noise-coding-evaluations)). Terminal-Bench 2.1 had to modify 26 of its 89 tasks after release ([GitHub](https://github.com/harbor-framework/terminal-bench-2-1)). Budget for this:

- Run every reference solution through the grader in CI.
- Have a second reviewer check every task that no model solves.
- Make tests read-only, and flag tampering with `#[cfg(test)]`, `process::exit` tricks and unexpected `unsafe`.
- Version the set (v1.0, v1.1) with a changelog.

### Pin everything and treat compilation as untrusted execution

Grading must never touch the network. Build one template crate per benchmark version that lists every allowed dependency at an exact version, run `cargo vendor --locked --versioned-dirs`, and bake `vendor/` plus the `[source]` replacement config into the image ([cargo vendor docs](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html)). Pin stable plus a dated nightly with `miri` and `rust-src` preinstalled, and run `cargo miri setup` at image build time. Whether that sysroot caches fully for offline use still needs confirming. If a model adds an unvendored crate, the offline build fails, and that counts as a task failure under published rules.

Compiling Rust executes code. `build.rs` scripts and proc macros run at build time, which is exactly how the August 2026 `proc-macro1` typosquat delivered its backdoor ([Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)). Run build and test in a fresh container for each task with these settings:

- `--network none`
- a read-only root plus a writable work dir and tmpfs
- memory equal to swap, a CPU cap and a pids limit
- a non-root user and dropped capabilities
- separate timeouts for build, tests and Miri

Inspect's docs call plain Docker "a good fit for standard low-risk evaluations." Higher-risk work calls for gVisor or VMs, and outputs should go to files because `exec` output truncates at 10MB ([Inspect](https://inspect.aisi.org.uk/sandboxing.html)). gVisor plugs into Docker via `--runtime=runsc` ([gVisor](https://gvisor.dev/docs/user_guide/quick_start/docker/)). Its overhead on heavy `cargo build` workloads, and whether Valgrind works under it, are unmeasured. In agentic mode, API keys stay in the harness outside the sandbox.

### Reuse Inspect AI and Harbor, and build only the Rust grader

No existing harness ships Miri or Clippy scoring, but none needs to be rebuilt from scratch:

| Harness | Sandbox | Fit |
|---|---|---|
| Inspect AI | Docker, local, k8s, Modal, Daytona | Best base: many providers, per-sample sandboxes, exec timeouts ([Inspect](https://inspect.aisi.org.uk/sandboxing.html)) |
| Harbor (Apache-2.0) | Docker, Daytona, Modal | Best for agentic tracks with Claude Code, OpenHands, Codex CLI; runs Terminal-Bench 2.0 ([Harbor](https://github.com/harbor-framework/harbor)) |
| MultiPL-E | Docker, `--network none` | Rust HumanEval only, as a contaminated baseline ([MultiPL-E](https://github.com/nuprl/MultiPL-E)) |
| simple-evals | None for Rust | Frozen since July 2025; avoid ([simple-evals](https://github.com/openai/simple-evals)) |

The recommended architecture stores each task as a directory with `prompt.md`, a starter crate, hidden `tests/`, a reference solution and `task.toml` (category, timeouts, Miri flag). One image holds the toolchains and vendored crates. A grader script emits JSON (compile, tests passed/total, Miri, Clippy count, fmt, perf ratio), and Inspect wraps it as a scorer. Optionally, the same tasks can be exported in Harbor format to rank CLI agents.

## About $1,400 in batch pricing buys a 19-model launch

Every major closed lab now sells a top, mid and cheap tier, so a balanced December 2026 lineup has about 19 models. Anthropic's list prices (official reference, cached 2026-11-03) are **Fable 5.2 $8/$40, Opus 5.5 $4/$20, Sonnet 5.5 $2/$10 and Haiku 5.5 $0.10/$0.50** per million input/output tokens. Haiku rises to $0.50/$2.50 above 100k-token prompts. **Message Batches cut both input and output by 50%** ([Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing)). Claude 4.7 and later models use a tokenizer that produces about 30% more tokens for the same text, so add roughly 30% to Claude rows. OpenAI, Google and Anthropic batch APIs are all 50% off. DeepSeek's off-peak rates are half of peak. Every vendor bills reasoning tokens as output ([OpenAI pricing](https://developers.openai.com/api/docs/pricing); [Gemini pricing](https://aistudio.google.com/docs/pricing); [DeepSeek pricing](https://api-docs.deepseek.com/quick_start/pricing); [OpenRouter](https://openrouter.ai/docs/use-cases/reasoning-tokens)).

The per-task token estimate scales Aider's raw data, about 12k input tokens and 1.6k–21k output tokens per two-attempt task ([Aider YAML](https://raw.githubusercontent.com/Aider-AI/aider/main/aider/website/_data/polyglot_leaderboard.yml)), up for a three-round Rust loop. That gives roughly **15k input and 16k output tokens per task-run at high reasoning**, or 600 task-runs per model:

| Model | In / out ($/MTok) | List, high effort | Batch / off-peak |
|---|---|---|---|
| Claude Fable 5.2 | 8 / 40 | $456 | $228 |
| gpt-6.3-astra | 8 / 40 | $456 | $228 |
| Claude Opus 5.5 | 4 / 20 | $228 | $114 |
| gemini-4-carbon | 4 / 20 | $228 | $114 |
| gemini-4-neon | 3 / 15 | $171 | $86 |
| gpt-5.3-codex | 1.75 / 14 | $150 | n/a |
| Claude Sonnet 5.5 | 2 / 10 | $114 | $57 |
| gpt-6.2-sol | 2 / 10 | $114 | $57 |
| Kimi K3.1 Pro (OpenRouter, unverified price) | 0.21 / 8.10 | $80 | n/a |
| grok-4.7 | 2 / 6 | $76 | n/a |
| gpt-6.1-terra, Qwen4 Max, deepseek-v4-pro, GLM-5.3, gemini-3.8-flash | ~0.75–1.50 / ~3.75–5 | $43–57 each | $21–29 where offered |
| deepseek-flash, MiniMax M3.1 Flash, Haiku 5.5, gpt-6-luna | ≤0.30 / ≤1.20 | $6–14 each | $3–7 |

Sources: [Claude](https://platform.claude.com/docs/en/about-claude/pricing), [OpenAI](https://developers.openai.com/api/docs/pricing), [Google](https://aistudio.google.com/docs/pricing), [xAI](https://docs.grok.com/docs/models), [DeepSeek](https://api-docs.deepseek.com/quick_start/pricing), [Together](https://www.together.ai/pricing), [OpenRouter](https://openrouter.ai/models?order=top-weekly&categories=programming).

The total is **about $2,360 at list prices and $1,400 with batching**. Dropping the two $8/$40 flagships brings it to about $950 batched. Medium effort cuts roughly 40%. The 30% contingency yields $1,800–3,100. The biggest uncertainty is token volume. No December 2026 per-task counts exist, and current models may reason far longer than 2025 models did. Run a **10-task pilot per model** before committing. Batching has a hidden cost: each repair round becomes its own batch, so a run can take days. Use batch for backfills and the standard API for launch-day runs of new models, where speed is what earns attention.

Route open-weight models through OpenRouter or Together, and record the upstream host and quantization. OpenRouter adds no inference markup but charges 5.5% on card credit purchases; bring-your-own-key is free up to $25k a month ([OpenRouter FAQ](https://openrouter.ai/docs/faq)). Quantization matters. Qwen2.5-Coder-32B fell from 71.4% to 53.4% on Aider's benchmark under Ollama's q4_K_M build ([Simon Willison](https://simonwillison.net/2024/Nov/23/quantization-matters/)). Local runs therefore belong in a separately labelled track.

Funding is thin and unproven. OpenAI's Researcher Access Program offers up to $1,000 in credits, but its focus is safety and societal impact ([OpenAI RAP](https://help.openai.com/en/articles/10139500-researcher-access-program-faq)). Anthropic's AI for Science credits target biology and life sciences ([Anthropic](https://www.anthropic.com/news/ai-for-science-program)). Its pricing page notes only that "academic and research discounts might be available," and that Max, Ultra and Team plans include monthly API credits ([Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing)). Google's free tier covers gemini-3.8-flash and hydrogen but not Carbon or Neon, and it uses submitted data for training. That is acceptable for public tasks but not for the private split ([Gemini pricing](https://aistudio.google.com/docs/pricing)). No source showed how Aider, LiveBench or DevQualityEval pay for their runs. Assume the first launch is self-funded. After that, approach vendor developer-relations teams with a credible board in hand, and add GitHub Sponsors.

## Stars follow a runnable harness and speed, not a fancy site

The most-cited independent coding board is a static page. Aider's table has six columns: model, percent correct, cost, command, edit-format compliance and edit format. Every row expands into the commit hash, version, reasoning effort, attempt-1 and attempt-2 pass rates, malformed-response counts, timeouts, tokens, seconds per case and the exact command ([Aider leaderboards](https://aider.chat/docs/leaderboards/)). Copy that pattern and add Rust columns: build rate, borrow-checker error share, Miri pass rate, Clippy warnings, `unsafe` usage, CIs and run spread. Include a visible benchmark version, a "post-cutoff only" toggle, and raw transcripts plus grader logs for every run. Get the governance right before launch. "The Leaderboard Illusion" faulted LMArena for undisclosed private testing, including one provider testing 27 variants and retracting scores ([arXiv 2504.20879](https://arxiv.org/abs/2504.20879)). Publish a policy of **no vendor pre-testing and no score retraction**.

Stars and influence diverge. As of 2026-12-16, Aider's polyglot-benchmark repo has only **232 stars**, while the Aider tool has 50,487 ([GitHub API](https://api.github.com/repos/SWE-bench/SWE-bench)). For comparison:

| Repo | Stars |
|---|---|
| SWE-bench | 6,344 |
| terminal-bench (v1) | 2,635 |
| evalplus | 1,851 |
| LiveBench | 1,364 |
| bigcode-evaluation-harness | 1,063 |
| LiveCodeBench | 983 |
| MultiPL-E | 325 |
| DevQualityEval | 187 |

The repos above 1k pair a paper with a harness people clone. So the 1k-star plan has three parts:

- **Ship a runnable harness:** a one-command local run that grades any model or any user's own Rust tasks.
- **Publish a write-up on arXiv.**
- **Be first and credible after each frontier release.** Simon Willison relayed Aider's results within days of launches for at least seven months, praising the maintainer as "very responsive at evaluating new models" ([Simon Willison](https://simonwillison.net/tags/aider/)), and aggregators then mirrored the numbers ([llm-stats](https://llm-stats.com/benchmarks/aider-polyglot)).

Automate new-model runs. Make every result quotable as one number plus a chart image. Offer a shields.io badge, though no evidence shows vendors adopt such badges.

The Rust community is a skeptical audience. rust-lang/rust adopted an LLM policy on 2026-08-05 that bars LLM-authored PRs, comments and docs and requires disclosure ([Inside Rust](https://blog.rust-lang.org/inside-rust/2026/08/05/rust-langrust-is-adopting-an-llm-policy/)). Forum users are debating a ban on unmarked AI posts ([users.rust-lang.org](https://users.rust-lang.org/t/update-forum-guidelines-rules-to-prohibit-posting-unmarked-ai-generated-post-content/143205)). Each launch channel has its own rules:

| Channel | Rules and best fit |
|---|---|
| This Week in Rust | Rejects LLM-written articles; its Project/Tooling section no longer takes PRs. A hand-written findings post fits "Observations/Thoughts" or "Research" ([TWiR README](https://github.com/rust-lang/this-week-in-rust)) |
| users.rust-lang.org Announcements | Moderators have flagged falling quality, so state the problem, method and license ([users forum](https://users.rust-lang.org/t/announcement-topic-category/142378)) |
| r/rust | Reportedly removes low-effort or AI-looking content. The rules were not readable directly, so check them by hand first ([threadfox](https://threadfox.vip/rules/rust)) |
| Show HN | Requires something people can try, bans vote solicitation, and excludes minor updates, so later results posts go out as normal submissions ([HN](https://news.ycombinator.com/showhn.html)) |

Frame every post around Rust, as in "what 20 models get wrong about the borrow checker," not around AI hype. Write it by hand, disclose any AI help, and launch within 24–72 hours of a major model release with that model already scored.

## Conclusion

The Rust-native graders are the cheapest part and also the moat. Miri, Clippy and offline cargo are free, and no competitor uses them as signals. Credibility costs more than compute. Writing and reviewing a few hundred original tasks, hardening the hidden tests and running three seeds per model is the real workload; the API bill is roughly the price of a used laptop. The 2026 API changes push this way too. With temperature gone on Claude and reasoning effort as an explicit, vendor-specific setting, any board that publishes single-run, default-setting numbers will be visibly wrong. A board that shows rank bands and effort-labelled rows wins the methodology argument by default.

One strategic tension needs a deliberate choice. Batch pricing halves costs but slows repair loops to days, while the main growth lever is speed after a release. Split the operating model: run the backlog in cheap batches, and keep a funded fast lane for launch-day runs of new frontier models. Aim for influence first and stars second. Aider's board shaped the conversation with 232 stars. Clearing 1k depends on the harness being something Rust developers want to run on their own code.
