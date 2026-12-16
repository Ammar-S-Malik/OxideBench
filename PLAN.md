# Plan: an open leaderboard of how well AI models write Rust

Status: draft plan, 2026-12-16. Nothing is built yet.
Evidence: [reports/Rust AI model leaderboard plan.md](reports/Rust%20AI%20model%20leaderboard%20plan.md) (research report with sources) and the notes in `research_notes/Rust AI model leaderboard plan/`.
Working name: **TBD** (see Decision 1). This plan calls it "the leaderboard".

---

## 1. Goal and how we'll know it worked

**Goal:** be the place Rust developers check to see which AI model writes the best Rust. Scores come only from Rust's own tools (rustc, cargo test, Miri and Clippy), never from opinion or from an AI acting as judge.

**Success measures, in order of importance:**

1. **Trust:** results are reproducible from the repo, and nobody finds a broken task or unfair setting we didn't already disclose.
2. **Speed:** a new frontier model is scored and posted within 72 hours of its public release.
3. **Reach:** results get cited by others (Simon Willison, model vendors, r/rust threads, aggregators).
4. **Stars:** 1,000+ GitHub stars. Comparable benchmark repos mostly sit at 200–2,000 stars, so this is a stretch goal. The repos above 1,000 all ship a runnable harness plus a write-up.

**Why this can win:** no existing board grades beyond "compiles and tests pass".
- Rust-SWE-bench, CRUST-Bench and RustEvo² are one-off academic studies.
- DevQualityEval's Rust set is saturated (top score 99.77%) and its scoring weights are proprietary.
- Aider has only 30 Rust tasks and was last updated in November 2025.
- Nobody scores undefined behaviour caught by Miri, Clippy cleanliness, `unsafe` use or the share of borrow-checker failures.

---

## 2. What gets measured

### Two tracks (reported separately, never blended)

| Track | What the model gets | Why |
|---|---|---|
| **A: one shot** | Task prompt and starter crate. One answer. | Raw ability. Cheapest to run. |
| **B: fix loop** | Same, plus up to 3 rounds of feedback: rustc/cargo diagnostics and the names of failing tests (never the test source code). | Matches how people really use AI on Rust. In CRUST-Bench, three rounds roughly doubled build rates and changed which model ranked first. |

An agent track, where the model gets a shell and acts like a coding agent, is **out of scope for v1**. It can be added later via Harbor (see §6).

### Scores per model row

- **Main score (pass rate):** share of tasks where the build succeeds, every hidden test passes, and (on unsafe tasks) Miri finds no undefined behaviour. Averaged over runs, shown with a 95% confidence interval.
- **Secondary columns:** these never change the ranking, so style noise can't swamp correctness.
  - build rate
  - share of failures that are borrow-checker or lifetime errors (rustc codes E0382, E0499, E0502, E0505, E0506, E0597, E0716, E0106 and similar)
  - Miri pass rate on unsafe tasks
  - Clippy warnings per 100 lines
  - `cargo fmt` clean rate
  - share of answers that used `unsafe` when the task didn't need it
  - average fix rounds (Track B)
  - cost per task in dollars
  - refusal, empty-answer and truncation rates

### Fairness rules (published, fixed per benchmark version)

- **Same instructions for every model:** one system prompt, one task-prompt template, one output format (whole-file replacement of the named files) and one output token cap.
- **Effort set explicitly and named in the row,** e.g. "Opus 5.5 (high)". Vendor defaults differ; Opus 5.5 defaults to `medium`. The launch rule is each vendor's `high` setting or its closest equivalent, and the exact native parameter is recorded for each row.
- **Claude can't be run at fixed randomness:** Claude's API now rejects temperature settings with an error, so no model gets temperature 0. Every model runs **3 times**, with its provider's defaults for everything except effort.
- **Infrastructure errors are retried and not counted:** API 5xx errors, rate limits and network failures. Refusals, empty output, truncation and malformed output count as failures, and their rates are published.
- **No vendor previews, no retractions:** nobody gets to test privately before publication, and a published score is never removed. Corrections are added as new versions with a changelog. This avoids the criticism LMArena got for undisclosed private testing ("The Leaderboard Illusion").

---

## 3. The task set

### Size and split

- **Launch target: 240 tasks.** 180 public plus 60 private (25%) that only the maintainers run.
- **Precision:** 240 tasks give about ±6.3 points of uncertainty per run at a 50% pass rate. Paired comparisons and 3 runs make the uncertainty smaller than that.
- **Growth:** about 400 tasks by v1.2.
- **Difficulty target:** the best model scores **30–60%** at launch. Refresh the set once the top score passes 80%; Aider did the same for this reason.

### Categories and launch weights

The weights are a judgment call informed by published failure studies, not measured. The pilot (Milestone 3) checks them.

| Category | Share | Tasks (of 240) | Example |
|---|---|---|---|
| Ownership and lifetimes | 20% | 48 | Make a self-referencing parser borrow-check without `clone()` everywhere |
| Traits, generics, associated types, generic associated types | 15% | 36 | Implement a trait with associated types and blanket impls |
| Multi-file refactor or issue fix | 15% | 36 | Fix a bug spanning 3 modules of a small crate |
| Async / tokio (Send, Sync, Pin, cancellation) | 10% | 24 | Make a future `Send` across an `.await` holding a lock |
| Unsafe code checked by Miri | 10% | 24 | Write a sound intrusive linked list; Miri must pass |
| Macros (`macro_rules!` and proc macros) | 10% | 24 | Write a derive macro for a builder pattern |
| Compile-error repair | 10% | 24 | Given code plus rustc errors, make it compile and pass tests |
| API and edition drift | 10% | 24 | Use APIs stabilised after the model's training cutoff; 2024-edition changes |

### Where tasks come from

- **Ranking tasks: original, written by people.** Freely licensed sets (Exercism and Rustlings are MIT; Rust by Example is MIT/Apache-2.0) are almost certainly already in model training data. They may be used only for a small, separately labelled "warm-up" tier.
- **Never use:** Advent of Code (its terms forbid redistribution and it asks people not to use AI) and LeetCode.
- **Date-stamp every task** by when its key material appeared (Rust release, crate release, API stabilisation). Each Rust stable release every 6 weeks is a source of fresh drift tasks. The site offers a "only tasks newer than the model's training cutoff" filter, as LiveCodeBench does. RustEvo² found models scored 56% on APIs from before their cutoff but only 33% on APIs from after it.
- **Canary string** in every task file (a unique random marker), so training-data contamination can at least be detected later.
- **Disclosure:** any AI help with task drafting goes in the task metadata. Every task is reviewed by a person before release.

### Task format

One directory per task:

```
tasks/<category>/<task-id>/
  task.toml        # id, category, date, source, difficulty, needs_miri, timeouts, allowed crates, canary
  prompt.md        # what the model sees
  starter/         # crate the model edits (Cargo.toml, src/...)
  tests/           # hidden tests, copied in only at grading time
  reference/       # reference solution (private tasks: stored outside the public repo)
```

### Quality gates for every task (enforced in CI)

1. The reference solution passes every grader step.
2. The starter crate fails the hidden tests, so the task isn't trivially solved.
3. Mutation testing with `cargo mutants` on the reference shows the tests catch inserted bugs. Surviving mutants need a reviewer's sign-off.
4. A second person reviews it, and must re-review any task no model solves after the pilot. In the SWE-bench Verified audit, 59.4% of the hard tasks checked turned out flawed.
5. Tests are read-only to the model. The grader flags tampering: edits under `tests/`, `#[cfg(test)]` tricks, `std::process::exit`, or `unsafe` on tasks that didn't ask for it.

---

## 4. Grader and sandbox

### Grading steps (one fresh container per task per run)

1. **Build:** `cargo build --frozen` (no network, exact lockfile). Records pass/fail and rustc error codes.
2. **Hidden tests:** copy `tests/` in, then `cargo nextest run` with per-test timeouts (slow-timeout plus terminate-after) and an overall time limit.
3. **Miri (unsafe tasks only):** `cargo +nightly-<pinned date> miri nextest run`, with flags `-Zmiri-strict-provenance` and `-Zmiri-many-seeds=0..8` and isolation on. Miri can show undefined behaviour but cannot prove code sound; the site says so.
4. **Clippy:** `cargo clippy --frozen` with the default lint groups plus a fixed, published list of `pedantic` lints. The Clippy docs warn against enabling whole `restriction`/`nursery` groups.
5. **Format:** `cargo fmt --check`.

The grader writes one JSON result per run:

```json
{ "task": "...", "model_row": "...", "run": 1, "track": "A",
  "build": true, "rustc_codes": [], "tests_passed": 12, "tests_total": 12,
  "miri": "pass|fail|n/a", "clippy_warnings": 3, "loc": 140, "fmt_clean": true,
  "used_unsafe": false, "fix_rounds": 0, "tampering": false,
  "tokens_in": 0, "tokens_out": 0, "cost_usd": 0.0, "stop_reason": "end_turn" }
```

### Toolchain pinning and offline dependencies

- **Pinned toolchains:** a stable release and a dated nightly (for Miri), recorded in the benchmark version. The image includes `miri` and `rust-src` and runs `cargo miri setup` at build time.
- **Fixed dependency list:** one list of allowed crates at exact versions (tokio, serde, etc.). `cargo vendor --locked --versioned-dirs` is run and baked into the image together with the `[source]` replacement config.
- **Extra crates fail:** if a model pulls in a crate not on the list, the offline build fails and the task counts as failed. The rule is published.

### Sandbox (generated code is untrusted)

Compiling Rust runs code: `build.rs` scripts and proc macros. The August 2026 `proc-macro1` backdoor used exactly that. Each step runs with:

- `docker run --network none`
- a read-only root filesystem, plus a writable work directory and a tmpfs
- memory limit equal to swap limit, a CPU cap and a process-count limit
- a non-root user, all capabilities dropped and `no-new-privileges`
- separate timeouts for build, tests and Miri
- output written to files, not captured stdout (Inspect truncates exec output at 10 MB)
- API keys kept only in the harness, never inside the container

**Optional extra isolation:** the gVisor runtime (`--runtime=runsc`). Its slowdown on cargo builds is unmeasured, so Milestone 2 measures it before we decide.

---

## 5. Repository layout

```
/                       README (what it is, results link, how to run), LICENSE-MIT, LICENSE-APACHE, CONTRIBUTING
/grader/                Rust crate: `rlb-grade` CLI (runs the 5 steps in a container, emits JSON)
/harness/               Python: Inspect AI tasks, model settings, Track B loop, cost tracking
/tasks/                 public tasks (format above); private tasks live in a separate private repo
/image/                 Dockerfile: pinned toolchains, vendored crates, clippy lint list
/results/<bench-ver>/   one JSONL file per model row with every run, plus a summary JSON
/site/                  static site (built from /results), deployed to GitHub Pages
/docs/                  methodology, fairness rules, changelog, task-writing guide
```

**Licences:** code MIT/Apache-2.0 (the Rust convention); tasks CC BY 4.0 with the canary string, plus a request not to train on them. A lawyer hasn't checked this choice; it's a recommendation, not a finding.

**Runnable by anyone:** this is the main lever for stars. Anyone can run one command:
- `rlb run --model <id> --tasks tasks/` scores any model on the public set with the user's own API key.
- `rlb grade <path-to-their-own-task>` grades the user's own Rust tasks in the same sandbox. That makes the tool useful beyond the leaderboard.

---

## 6. Harness

- **Inspect AI** (UK AI Security Institute, open source) is the base. It already handles many model providers, one sandbox per sample, timeouts and logging. We add:
  - a Rust scorer that calls `rlb-grade`
  - the Track B loop (send diagnostics back, up to 3 rounds)
  - per-row effort settings
  - cost accounting from each response's token usage
- **Model access:**
  - Closed models: each vendor's own API.
  - Open-weight models: OpenRouter or Together, recording the hosting provider and quantization for each row.
  - Local models: shown in a separate, labelled track only. One 4-bit build dropped a model's Aider score from 71% to 53%.
- **Batch APIs** (half price at Anthropic, OpenAI and Google) for backlog runs. Track B sends each fix round as a new batch, so a batched run can take days.
- **Standard API** for launch-day runs on new models, where speed matters most.
- **Harbor** (the Terminal-Bench harness) is the later route to an agent track for Claude Code, Codex CLI, OpenHands and similar. Not in v1.

---

## 7. Statistics and reporting

- **3 runs per model row:** the score is the mean pass@1.
- **Uncertainty:** 95% confidence intervals by bootstrap over tasks and runs. Errors are clustered by task source, as Miller's evaluation-statistics paper recommends.
- **Head-to-head comparisons are paired,** i.e. on the same tasks.
- **Ties:** models whose intervals overlap share a rank band (e.g. "1–3") instead of a strict order.
- **Machine limits** for the grader are fixed and published, since infrastructure alone moved Terminal-Bench scores by up to 6 points.
- **Contamination signal:** the gap between public and private task scores is published per model. A big gap flags possible memorisation.

---

## 8. Models and budget

### Launch lineup (19 rows, all at high effort)

The model IDs and prices below came from pricing pages and resellers collected on 2026-12-16. The Anthropic rows are confirmed from Anthropic's official reference; every other ID gets re-checked at the pilot.

| Group | Models |
|---|---|
| Anthropic | Claude Fable 5.2, Opus 5.5, Sonnet 5.5, Haiku 5.5 |
| OpenAI | gpt-6.3-astra, gpt-6.2-sol, gpt-6.1-terra, gpt-6-luna, gpt-5.3-codex |
| Google | gemini-4-carbon, gemini-4-neon, gemini-3.8-flash |
| xAI | grok-4.7 |
| Open-weight | deepseek-v4-pro, deepseek-flash, Kimi K3.1 Pro, GLM-5.3, Qwen4 Max, MiniMax M3.1 Flash |

### Cost

Estimate: about 15k input and 16k output tokens per task-run at high effort with up to 3 fix rounds, scaled up from Aider's per-task numbers.

| Option | Estimated cost |
|---|---|
| All 19 rows, 240 tasks × 3 runs, list price | ~$2,830 |
| Same, batch/off-peak where offered | ~$1,680 |
| Without the two $8/$40 flagships, batched | ~$1,140 |
| Track A only (one shot, much less output) | roughly a third of the above |
| One new model per month, fast lane (240 × 3, standard API, mid-price model) | $60–280 per model |

(These are the research report's 200-task figures scaled by 1.2 for 240 tasks.)

**Biggest unknown:** how many tokens 2026 models actually spend. Milestone 3 runs a **10-task pilot per model** (about $1–25 per model) before any full run, and the budget is re-estimated from that.

**Funding:**
- Assume we pay for the first launch ourselves.
- After launch, with a credible board to point to, ask vendor developer-relations teams for credits and add GitHub Sponsors.
- OpenAI's researcher programme (up to $1,000) is aimed at safety research, so not a sure thing.
- Max, Ultra and Team Claude plans include monthly API credits, which could cover the Claude rows.
- Don't run the private split on free tiers whose terms allow training on what we send (e.g. Google's free tier).

---

## 9. The results site

- **Static site on GitHub Pages,** built from `/results`; no server. Aider's leaderboard proves a plain table is enough.
- **Main table:** rank band, model row (with effort), pass rate ± confidence interval, then the secondary columns from §2, cost per task and date run. Tabs switch between Track A and B.
- **Toggles:** public / private / all tasks; "only tasks newer than the model's cutoff"; filter by category.
- **Row detail:** benchmark version, toolchain versions, exact command, token counts, per-category scores, the run-to-run spread, and links to raw transcripts and grader logs for every run.
- **Per-task page:** which models solved it, with rustc error codes. Good material for "what models get wrong about the borrow checker" posts.
- **Downloads and badges:** results as JSON/CSV; a shields.io badge per model.
- **Methodology page,** written by a person, linked from every post.

---

## 10. Milestones

Times assume one person part-time (~10 h/week) with Rust experience. Writing tasks is the long pole.

| # | Milestone | Done when | Time |
|---|---|---|---|
| 0 | **Decisions** | The open decisions in §13 are answered | 1 week |
| 1 | **Grader + image** | `rlb-grade` runs all 5 steps offline in the locked-down container. 10 hand-written seed tasks pass their own reference solutions. gVisor overhead measured. | 2–3 weeks |
| 2 | **Harness, Track A** | Inspect integration scores 3 cheap models on the seed tasks end to end, with JSON results and cost tracking | 2 weeks |
| 3 | **Pilot** | 40 tasks (5 per category) × all 19 rows × 1 run. Token budget re-estimated. Category weights and difficulty checked: is the top score in 30–60%? | 2 weeks, ~$100–300 |
| 4 | **Task set v1.0** | 240 reviewed tasks (180 public, 60 private), all passing the quality gates | 8–12 weeks (the bulk of the work) |
| 5 | **Track B + stats** | Fix loop, bootstrap intervals, rank bands, contamination gap | 2 weeks (alongside M4) |
| 6 | **Full run + site** | 19 rows × 240 tasks × 3 runs × 2 tracks published on the static site, with all logs | 2 weeks, budget per §8 |
| 7 | **Write-up** | Methodology paper (arXiv-style PDF) plus a human-written blog post of findings | 2 weeks |
| 8 | **Launch** | Timed to the next major model release (see §11) | 1 week |

Rough total: **4–6 months** part-time. Track B and the stats work can happen alongside the task writing.

---

## 11. Launch and keeping attention

**Ground rules:**
- **Written by people, with any AI help disclosed.** The Rust community is wary of AI-generated content: rust-lang/rust banned LLM-authored contributions in August 2026, and r/rust removes posts that look AI-generated. Our own launch posts must be written by you, lead with methodology, and disclose any AI help.
- **Frame it around Rust, not AI hype,** e.g. "What 19 AI models get wrong about the borrow checker".

**Launch sequence:**
1. **Timing:** hold the finished board until a major model release, then score that model and launch within **24–72 hours**.
2. **Same day:**
   - **r/rust post:** check the subreddit rules by hand first; we couldn't read them automatically.
   - **Show HN:** allowed because people can run the harness themselves with no sign-up. Never ask anyone for upvotes on either site.
3. **Same week:**
   - users.rust-lang.org Announcements: state the problem, method and licence.
   - This Week in Rust: submit the findings blog post under "Observations/Thoughts" or "Research", since the project-updates section no longer takes pull requests and LLM-written articles are rejected.
4. **After launch:** send the results to people who amplify benchmark results (e.g. Simon Willison) and to model vendors' developer-relations teams.

**Afterwards:**
- Score every major new model within 72 hours. Later updates go out as normal posts (Show HN doesn't allow minor updates).
- Refresh tasks with each Rust stable release (every 6 weeks).
- Accept community task contributions through a PR template and the review gates in §3.
- Publish a versioned changelog.

---

## 12. Risks and how we handle them

| Risk | Mitigation |
|---|---|
| Broken or ambiguous tasks undermine trust | Quality gates in §3, second reviewer, mutation testing, public issue tracker, versioned fixes with no silent changes |
| Models memorise public tasks | 25% private split, date stamps with a post-cutoff filter, canary strings, publish the public vs private gap |
| Costs exceed the estimate (2026 models reason longer) | 10-task pilot per model first; drop or defer flagship rows; Track A only as a fallback |
| Unfair settings accusations | Fixed published rules, effort named in each row, raw logs public, no vendor previews |
| Rust community rejects it as AI slop | Human-written posts and methodology, AI help disclosed, Rust-first framing, useful standalone grader |
| Someone launches a similar board first | Ship Track A on a smaller set early if a competitor appears; the Miri/Clippy signals and the runnable grader remain the differentiators |
| Malicious or runaway generated code | Network-less, read-only, resource-limited containers; optional gVisor |
| Maintenance burden after launch | Automate new-model runs (one command plus CI); budget the fast lane; accept contributions |
| Score stays below 1k stars | Treat influence as the primary goal; the standalone `rlb grade` tool gives Rust devs a reason to star beyond the leaderboard |

---

## 13. Decisions needed from you

1. **Name.** Must not clash with existing projects ("rustbench" and "RUST-BENCH" are already used). Check GitHub, crates.io and domains before choosing.
2. **Budget ceiling** for the launch run: about $1,100 (no flagships), $1,700 (all 19, batched) or Track A only (about a third).
3. **Who writes tasks.** You, collaborators, or community contributions from day one? Your own Rust experience sets the quality bar.
4. **Where the private split lives** and who can run it (e.g. a private GitHub repo with you as sole runner).
5. **Paper:** aim for an arXiv write-up (helps credibility and stars) or a blog post only?
6. **Your public identity** on the launch posts: personal account or a project organisation.

Once these are settled, Milestone 1 can start.
