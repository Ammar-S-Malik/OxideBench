# Plan: OxideBench, an open leaderboard of how well AI models write Rust

Status: draft plan, updated 2026-12-16 with the owner's answers. Nothing is built yet.
Evidence: [reports/Rust AI model leaderboard plan.md](reports/Rust%20AI%20model%20leaderboard%20plan.md) (research report with sources) and the notes in `research_notes/Rust AI model leaderboard plan/`.
Name: **OxideBench** (chosen 2026-12-16). Command-line tool: `oxb`; grader: `oxb-grade`. GitHub: Ammar-S-Malik/OxideBench.

**Constraints set by the owner (2026-12-16):**
- **Budget: $0.** No paid API calls. See §8 for how models get run anyway.
- **People:** one maintainer (Ammar-S-Malik), open to community contributions from day one.
- **Write-ups:** both an arXiv paper and a blog post.
- **Account:** everything is published under the personal GitHub account Ammar-S-Malik, and all work goes straight to `main`.

---

## 1. Goal and how we'll know it worked

**Goal:** be the place Rust developers check to see which AI model writes the best Rust. Scores come only from Rust's own tools (rustc, cargo test, Miri and Clippy), never from opinion or from an AI acting as judge.

**Success measures, in order of importance:**

1. **Trust:** results are reproducible from the repo, and nobody finds a broken task or unfair setting we didn't already disclose.
2. **Speed:** a new model that we can run for free (or that someone submits) is scored and posted within 72 hours of its public release.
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

**What the "private split" is:** a set of tasks kept out of the public repo, so no AI company can train on them, and run only by the maintainer. If a model scores much higher on the public tasks than on the private ones, it has probably memorised the public ones. That gap is the warning sign.

**With $0 and one maintainer, the private split is small and has rules:**
- It lives in a separate **private** GitHub repo that only Ammar-S-Malik can see.
- It is sent only to providers whose terms say they don't keep or train on inputs, and only on runs the maintainer does. **Never** on free tiers that may train on what we send (e.g. Google's free Gemini tier, Mistral's Experiment tier, some OpenRouter free providers).
- Community-submitted runs only ever see public tasks.
- Main defence against memorisation: date-stamped tasks plus a "post-cutoff only" filter, since that costs nothing. The private split is a second check.

- **Launch target: 240 tasks.** 200 public plus 40 private (about 15%).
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
4. A second person reviews it. With one maintainer: you review every community task, and community reviewers are asked to review yours (a "needs review" label on the PR). Any task no model solves after the pilot gets a second look before release. In the SWE-bench Verified audit, 59.4% of the hard tasks checked turned out flawed.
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
- output written to files, not captured stdout (large outputs would otherwise be truncated)
- API keys kept only in the harness, never inside the container

**Optional extra isolation:** the gVisor runtime (`--runtime=runsc`). Its slowdown on cargo builds is unmeasured, so Milestone 2 measures it before we decide.

---

## 5. Repository layout

```
/                       README (what it is, results link, how to run), LICENSE-MIT, LICENSE-APACHE, CONTRIBUTING
/grader/                Rust crate: `oxb-grade` CLI (runs the 5 steps in a container, emits JSON)
/harness/               Rust crate: `oxb` CLI (sends tasks to models, extracts answers, calls oxb-grade, totals results)
/tasks/                 public tasks (format above); private tasks live in a separate private repo
/image/                 Dockerfile: pinned toolchains, vendored crates, clippy lint list
/results/<bench-ver>/   one JSONL file per model row with every run, plus a summary JSON
/site/                  static site (built from /results), deployed to GitHub Pages
/docs/                  methodology, fairness rules, changelog, task-writing guide
```

**Licences:** code MIT/Apache-2.0 (the Rust convention); tasks CC BY 4.0 with the canary string, plus a request not to train on them. A lawyer hasn't checked this choice; it's a recommendation, not a finding.

**Runnable by anyone:** this is the main lever for stars. Anyone can run one command:
- `oxb run --model <id> --tasks tasks/` scores any model on the public set with the user's own API key.
- `oxb grade <path-to-their-own-task>` grades the user's own Rust tasks in the same sandbox. That makes the tool useful beyond the leaderboard.

---

## 6. Harness

- **`oxb`, our own small Rust CLI, is the harness** (changed from Inspect AI on 2026-12-16). Every provider in the $0 lineup (Groq, NVIDIA NIM, OpenRouter, Gemini) speaks the OpenAI-style chat API, and Ollama has its own simple API, so one client covers them. Inspect's main extras (sandboxes, scoring) are already done by `oxb-grade`, and a Rust tool installed with `cargo install` suits a Rust audience better than a Python stack. It handles:
  - one fixed system prompt, task template and answer format (`File: <path>` plus the whole file), versioned as `PROMPT_VERSION`
  - lenient but recorded answer extraction (how each answer was read is saved with its result)
  - rate limits and retries per provider, resuming after interruptions without paying for an answer twice
  - token and cost accounting from each response
  - built-in `reference` and `starter` self-tests that must score 100% and 0% (run in CI)
  - still to add: the Track B loop (send diagnostics back, up to 3 rounds) and batch APIs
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

## 8. Models and budget: running at $0

**The key fact:** grading costs nothing. Rust's tools run free on your PC or on GitHub Actions, which is free and unlimited for public repos on standard runners. Only *asking the models* costs money. So the plan splits the work: we get model answers from free sources and from the community, and we always grade them ourselves.

### Where model answers come from

| Source | Cost | Which models | Limits (third-party reports, Dec 2026; check each official page first) |
|---|---|---|---|
| **Groq free tier** | $0 | Open-weight models it hosts | About 30 requests/min and 1,000/day per model. Reported to keep no inference data; confirm in its terms before sending private tasks. |
| **NVIDIA NIM (free developer program)** | $0 | Many open-weight models | Reported around 40 requests/min; daily cap unclear. Terms say "for prototyping", so check that a public benchmark is allowed. |
| **OpenRouter `:free` models** | $0 | A rotating set of free open-weight models | 20 requests/min and **50/day in total** across all free models (1,000/day only after a $10 purchase). Some free providers may train on prompts, so public tasks only. |
| **Google AI Studio free tier** | $0 | Gemini Flash / Flash-Lite only (no Pro, Carbon or Neon) | Reported around 20 requests/day on Flash. Inputs may be used for training, so public tasks only. |
| **Your PC** (RTX 5060, 16 GB RAM) | $0 (electricity) | Small open coding models (about 7–14B, 4-bit) via Ollama or llama.cpp | Slow but unlimited. Shown in a separately labelled "local" track, since 4-bit compression lowers scores. |
| **Community submissions** | $0 to us | Anything people have keys for, frontier models included | People run `oxb run` with their own keys and open a PR with the raw answers. **We re-grade every answer ourselves** in CI, so the scores are ours. |
| **Open-source programs** (after launch) | $0 | Claude, OpenAI | Anthropic's "Claude for Open Source" and OpenAI's "Codex for Open Source" give maintainers plan time or API credits. Both look for an established project (one source cites 500+ dependent repos for Claude's), so apply once the repo has traction. |

GitHub Models is left out because one source says it was retired in July 2026, which couldn't be confirmed.

### How many requests a full run needs

- 240 tasks × 3 runs = 720 answers per model in Track A.
- Track B adds up to 3 fix rounds, so up to about 2,900 requests per model in the worst case. Most tasks stop early.
- **What that means in practice:**
  - Groq, at 1,000 requests a day, can finish a model in a few days.
  - OpenRouter's free cap of 50 a day would take about 2 months per model. Use it only for Track A on one or two models.
  - The Gemini free tier is too small for a full run. Use it for a labelled Track A sample.

### What $0 does to the launch

**Honest trade-off:** at $0 we can't run the big paid frontier models (Claude Opus/Fable, GPT flagships, Gemini Pro) ourselves, and those are the rows people care about most. The plan handles that three ways:

1. **Launch with what's free:** the best open-weight models via Groq and NIM, plus free Gemini Flash and local models. "Which model can I run myself for Rust?" is interesting to Rust devs on its own.
2. **Accept community submissions from day one,** clearly labelled "community-submitted, re-graded by us". A submission includes the model ID, settings, timestamps and raw API responses. We spot-check by asking a submitter to re-run a sample; anything that doesn't match is flagged publicly, never silently removed.
3. **Apply to the Anthropic and OpenAI open-source programs** once the repo shows traction, then add maintainer-run frontier rows.

**If money appears later:** the earlier estimate still holds. About $1,700 for 19 models × 240 tasks × 3 runs with batch discounts, or about $1,100 without the two priciest models.

### Launch lineup (free sources; re-check IDs at the pilot)

- **Open-weight via Groq / NVIDIA NIM:** the top coding models each hosts at pilot time (e.g. DeepSeek, Qwen, Kimi or GLM families). The exact list depends on what's free that month.
- **Google:** free-tier Gemini Flash (Track A sample, public tasks only).
- **Local:** 2–3 small coding models that fit an 8 GB card.
- **Frontier:** community-submitted rows only, until program credits arrive.

### Setup needed on your PC

This PC doesn't have the tools installed yet. Milestone 1 includes installing:
- **Rust:** rustup, with stable and a pinned nightly.
- **Docker Desktop** (with WSL 2) for the sandbox.
- **Ollama** for the local track.

GitHub Actions can run the grader too, so heavy grading doesn't have to happen on your machine.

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
| 0 | **Name + setup** | Name chosen; Rust, Docker Desktop and Ollama installed; repo renamed; licence files added | 1 week |
| 1 | **Grader + image** | `oxb-grade` runs all 5 steps offline in the locked-down container, locally and in GitHub Actions. 10 hand-written seed tasks pass their own reference solutions. gVisor overhead measured. | 2–3 weeks |
| 2 | **Harness, Track A** | `oxb run` scores one Groq model and one local model (NVIDIA NIM deferred: its sign-up site was too unreliable) on the seed tasks end to end, with JSON results | 2 weeks |
| 3 | **Pilot ($0)** | 40 tasks (5 per category) × the free lineup × 1 run. Request counts and daily limits measured. Category weights and difficulty checked: is the top score in 30–60%? | 2 weeks |
| 4 | **Task set v1.0** | 240 reviewed tasks (200 public, 40 private), all passing the quality gates. Opened to community task PRs once the task-writing guide and CI checks exist. | 8–12 weeks (the bulk of the work) |
| 5 | **Track B + stats** | Fix loop, bootstrap intervals, rank bands, contamination gap | 2 weeks (alongside M4) |
| 6 | **Submissions pipeline** | `oxb run` writes a submission bundle; a CI workflow re-grades any submission PR and posts the scores; submission guide written | 2 weeks (alongside M4) |
| 7 | **Full run + site** | Free lineup × 240 tasks × 3 runs × 2 tracks published, with all logs; any community frontier rows included and labelled | 3–4 weeks (spread over days to fit free-tier daily limits) |
| 8 | **Write-up** | Paper and blog post, both written by you (see §11) | 2–3 weeks |
| 9 | **Launch** | Timed to the next major model release (see §11) | 1 week |

Rough total: **5–7 months** part-time. Track B, the stats and the submissions pipeline can happen alongside task writing. Free-tier daily caps make the full run slower than a paid one.

### Progress (updated 2026-12-17)

- **Milestone 0: done.** Named OxideBench; repo renamed to `Ammar-S-Malik/OxideBench`; MIT/Apache-2.0 licences for code and CC BY 4.0 for tasks; Rust 1.100.1, nightly-2026-12-01 with Miri, cargo-nextest 0.9.154 and Docker Desktop installed. Ollama is still to install for the local track.
- **Milestone 1: mostly done.** `oxb-grade` (in `grader/`) runs all 5 steps, detects tampering, and has `grade` and `check` commands. 10 seed tasks across 7 categories pass the quality gates. Sandbox image in `image/Dockerfile`; CI in `.github/workflows/ci.yml`. Drift category added: `edition-2024-port` and `async-closures` (12 tasks across all 8 categories). The grader now also flags a changed crate edition as tampering (an edition-2021 downgrade would otherwise pass the edition task untouched). Still to do: measure gVisor overhead (needs Linux; Docker Desktop on Windows has no gVisor) and add `cargo mutants` to the quality gates.
- **Milestone 2: done.** `oxb` (in `harness/`) runs Track A end to end: prompt, answer, extraction, grading in the sandbox, totals with a 95% interval. The reference self-test scores 12/12 and the starter 0/12 in Docker; both run in CI. 14 unit tests cover answer extraction, retries and both API styles. First real run: Qwen2.5-Coder 7B (4-bit, local via Ollama 0.40.22 on an 8 GB RTX 5060) scored 0/12; the answers were read correctly and failed on genuine compile errors. Hosted run: `openai/gpt-oss-120b` on the Groq free tier scored 5/12 = 42% (95% CI 19–68%), inside the 30–60% target band; it passed macros, ownership and traits, failed async, drift, repair, unsafe and the multi-file task (8/9 tests). All 7 failures checked by hand: genuine compile errors or a missed tie-break rule; the 2 tampering flags were real `unsafe` use on tasks that forbid it. Groq's 8,000 tokens/minute free limit made the 12 tasks take 5 minutes (the harness waited out each 429). NVIDIA NIM is deferred to the pilot or later because its sign-up site was too unreliable; OpenRouter `:free` models are the backup second hosted provider.
- **Milestone 3: tasks written.** 28 new original tasks bring the set to the pilot's 40 (5 per category); every one passes the quality gates (Miri for the 5 unsafe tasks). Async now has 3 std-only and 2 tokio tasks; drift adds RPITIT/async-fn-in-trait (Rust 1.75), the edition-2024 unsafe changes and trait upcasting (Rust 1.86). First pilot row: `openai/gpt-oss-120b` on the Groq free tier passed **22/40 = 55% (95% CI 40–69%)**, inside the 30–60% band but near its top. By category: ownership 5/5, repair 4/5, drift 3/5, macros 3/5, multifile 3/5, async 2/5, traits 2/5, unsafe 0/5. 28/40 answers built; Miri passed 0/5 (typed-arena passed all tests but Miri found a Stacked Borrows violation). All 18 failures checked by hand: each is a genuine compile error, a missed requirement the prompt states (e.g. bound-free impls, `Send`/`Sync`, `Default`), a macro repetition error, or undefined behaviour; 3 tampering flags were real `unsafe` use on tasks that forbid it. Ownership (5/5) and repair (4/5) look too easy for a strong model; unsafe (0/5) is the hardest category. Groq's free tier sometimes rejects a request with HTTP 413 when prompt plus expected output exceed its 8,000 tokens/minute window; rerunning resumed each time (2 restarts). Both tool gaps found in the pilot are fixed: `oxb` now waits a full minute and retries Groq's 413 rate-limit error, and the grader keeps test-build errors and Miri's undefined-behaviour report in `diagnostics` (previously empty). Self-tests after the fixes: reference 40/40, starter 0/40. Still to do: more pilot rows (local model, a second hosted provider), then revisit category weights and add harder ownership and repair tasks.
- **Milestone 3: pilot rows (2026-12-17).** 4 harder tasks added (ownership: `cow-pipeline`, `vec-map`; repair: `event-bus`, `generic-stats`), 44 in total; all 44 pass the quality gates in Docker. Four models, one run each:

  | Model | Total | Own. | Repair | Drift | Macros | Multi | Async | Traits | Unsafe |
  |---|---|---|---|---|---|---|---|---|---|
  | gpt-oss-120b (Groq) | 24/44 = 55% (CI 40–68%) | 6/7 | 5/7 | 3/5 | 3/5 | 3/5 | 2/5 | 2/5 | 0/5 |
  | gpt-oss-20b (Groq) | 18/44 = 41% (CI 28–56%) | 3/7 | 5/7 | 2/5 | 0/5 | 4/5 | 3/5 | 1/5 | 0/5 |
  | Qwen3.8 27B (Groq) | 5/44 = 11% (CI 5–24%) | 1/7 | 0/7 | 1/5 | 0/5 | 1/5 | 1/5 | 0/5 | 1/5 |
  | Qwen2.5-Coder 7B (Ollama, local) | 2/44 = 5% (CI 1–15%) | 0/7 | 1/7 | 1/5 | 0/5 | 0/5 | 0/5 | 0/5 | 0/5 |

  The top score stays inside the 30–60% band and the models spread out in the expected order. The new hard tasks work: gpt-oss-120b failed `vec-map` and `event-bus`, the smaller models failed all four or all but one. Unsafe remains the hardest category (one Miri pass in 20 attempts, Qwen3.8 on `typed-arena`). Caveat on the Qwen3.8 row: 6 of its 8 "no code" answers were attempts to call tools (`<tool_call>` read_file) although Track A offers none; this counts as a failure under the single-shot rules, but the row should carry a note and is a reason to keep Track B (agentic) on the roadmap. One more harness fix: Groq counts the requested output cap (`max_tokens`) against its 8,000 tokens/minute budget, so a 413 can never succeed by waiting alone; `oxb` now reads the "Limit"/"Requested" figures from the 413 and lowers that request's output cap to fit (floor 1,024 tokens), noting it in the log. gpt-oss-120b needed it twice (cap 15,225 then 14,066); no answer was cut short by it. Still to do: a second hosted provider (OpenRouter `:free`), then 3 runs per model for confidence intervals.
- **Milestone 4: started (2026-12-17).** First batch of 16 new tasks, 2 per category, bringing the set to 60 of the 240 target: async `watch-channel` (std only) and `first-ok` (tokio, cancellation); unsafe `rc-lite` (Rc/Weak) and `grid-columns` (simultaneous mutable column views); traits `matrix-ops` (const-generic operators, scalar on either side) and `handler-args` (extractor-style handler impls for 0–4 arguments); macros `bitfield-macro` and `enum-dispatch`; drift `disjoint-mut` (`get_disjoint_mut`, `as_chunks`, `extract_if`, Rust 1.86–1.88) and `lazy-globals` (`static mut` to `LazyLock`/`OnceLock`); multi-file `url-router` and `ledger-import` (7 bugs each); ownership `lru-cache` (index-linked, no `Rc`/`unsafe`) and `line-index` (fix lifetimes so results outlive the index); repair `inventory-borrows` (11 borrow-checker errors) and `worker-pool` (Send/Sync/scoped-thread errors). While writing `rc-lite`, Miri caught a Stacked Borrows violation in the first reference (a reference to the whole allocation while its value was being dropped); the fix borrows only the count fields, and the task now tests that case. gpt-oss-120b (Groq) passed 5 of the 16 new tasks (`watch-channel`, `first-ok`, `url-router`, `ledger-import`, `lru-cache`), for 29/60 = 48% (95% CI 36–61%) on the full set, still inside the 30–60% target. All 11 failures were checked by hand and are the model's own: 8 don't compile (e.g. the nightly-only `drain_filter`, an orphan-rule `impl Mul<Matrix> for T`, an unconstrained `Args` parameter, a non-`pub` `CALLS` the prompt asks for), and `rc-lite` and `grid-columns` pass their tests but fail Miri, so unsafe is still 0/7 for this model. Still to do for M4: about 180 more tasks, the private split, the contributor guide plus CI checks for community task PRs, and `cargo mutants` on every task.
- **Milestone 4: 102 tasks (2026-12-17).** 42 more original tasks across all 8 categories (two batches, plus `stack-vm` and `mini-template` multi-file tasks with 7 bugs each, each bug checked to fail a test on its own). All 92 tasks present at the last full check passed the quality gates in Docker; the 10 newest passed locally (Miri included for the unsafe ones). Added `oxb-grade lint` (metadata, duplicate ids/canaries) and CI that checks only the changed task folders on task PRs, plus PR and issue templates and a fuller CONTRIBUTING guide. `scripts/mutants.sh` runs cargo-mutants on each reference; first results found one real gap (`broadcast-channel` `is_empty`, fixed). Two duplicate ids from a scaffolding mistake were found by the lint and fixed (`numeric-stats`, `event-hub`; `repair/generic-stats` restored unchanged). Still to do: Groq rows on the 42 new tasks, the rest of the mutation run, about 140 more tasks, the private split.

---

## 11. Launch and keeping attention

**Ground rules:**
- **Everything posts from your personal account, Ammar-S-Malik** (GitHub repo, Reddit, HN, forum), so a real person stands behind it.
- **Written by people, with any AI help disclosed.** The Rust community is wary of AI-generated content: rust-lang/rust banned LLM-authored contributions in August 2026, and r/rust removes posts that look AI-generated. Our own launch posts must be written by you, lead with methodology, and disclose any AI help.
- **Frame it around Rust, not AI hype,** e.g. "What AI models get wrong about the borrow checker".

**Launch sequence:**
1. **Timing:** hold the finished board until a major model release, then score that model and launch within **24–72 hours**.
2. **Same day:**
   - **r/rust post:** check the subreddit rules by hand first; we couldn't read them automatically.
   - **Show HN:** allowed because people can run the harness themselves with no sign-up. Never ask anyone for upvotes on either site.
3. **Same week:**
   - users.rust-lang.org Announcements: state the problem, method and licence.
   - This Week in Rust: submit the findings blog post under "Observations/Thoughts" or "Research", since the project-updates section no longer takes pull requests and LLM-written articles are rejected.
4. **After launch:** send the results to people who amplify benchmark results (e.g. Simon Willison) and to model vendors' developer-relations teams.

**Paper and blog post (both):**
- **Blog post:** a findings write-up, e.g. "What AI models get wrong about Rust's borrow checker", on your own site or dev.to. It doubles as the This Week in Rust submission.
- **Paper:** a methodology paper on arXiv, in the cs.SE (software engineering) category. Two catches:
  - **Endorsement:** since January 2026, first-time arXiv authors need an endorsement from an established author in the category; a university email no longer counts on its own. Plan to ask a researcher who works on Rust or code-generation benchmarks (for example an author of Rust-SWE-bench, RustEvo² or CRUST-Bench), showing them the finished paper and repo.
  - **Writing:** arXiv now bans authors for a year over AI-written submissions they didn't check. Write it yourself, and disclose any AI help.
- **Fallback if no endorsement comes:** publish the paper on **Zenodo**. It gives a citable DOI with no endorsement needed. Move it to arXiv once endorsed.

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
| Models memorise public tasks | Private split (about 15%), date stamps with a post-cutoff filter, canary strings, publish the public vs private gap |
| No frontier models at launch ($0 budget) | Launch on open-weight and local models; community-submitted frontier rows re-graded by us; apply to Anthropic/OpenAI open-source programs once the repo has traction |
| Free tiers shrink or vanish (Cerebras and possibly GitHub Models already did in 2026) | Use several providers; keep the harness provider-agnostic; record which provider served each row |
| Fake or tampered community submissions | We re-grade every answer ourselves; raw API responses required; spot-check re-runs; "community" label on every such row |
| One maintainer burns out | Automate runs and re-grading in CI; accept task and result PRs; keep v1 scope to Tracks A and B only |
| No arXiv endorsement | Publish on Zenodo with a DOI first; move to arXiv once endorsed |
| Unfair settings accusations | Fixed published rules, effort named in each row, raw logs public, no vendor previews |
| Rust community rejects it as AI slop | Human-written posts and methodology, AI help disclosed, Rust-first framing, useful standalone grader |
| Someone launches a similar board first | Ship Track A on a smaller set early if a competitor appears; the Miri/Clippy signals and the runnable grader remain the differentiators |
| Malicious or runaway generated code | Network-less, read-only, resource-limited containers; optional gVisor |
| Maintenance burden after launch | Automate new-model runs (one command plus CI); accept contributions |
| Score stays below 1k stars | Treat influence as the primary goal; the standalone `oxb grade` tool gives Rust devs a reason to star beyond the leaderboard |

---

## 13. Decisions

**Settled on 2026-12-16:**

| # | Question | Answer |
|---|---|---|
| 2 | Budget | $0 (see §8) |
| 3 | Who writes tasks | You, plus community contributions once the task guide and CI checks exist |
| 4 | Private split | Small (about 40 tasks) in a private repo only you can see; sent only to no-training providers (see §3) |
| 5 | Paper | Both arXiv (cs.SE, needs an endorser; Zenodo as fallback) and a blog post |
| 6 | Public identity | Personal account Ammar-S-Malik; all work pushed to `main` |
| 1 | Name | **OxideBench** ("oxidize" is Rust slang for rewriting in Rust). Checked 2026-12-16: no crate, no GitHub repo of that name. Tool `oxb`, grader crate `oxb-grade`. |

All six decisions are settled. Work has started on Milestones 0 and 1 (§10).
