# Methodology best practices and lessons from existing LLM coding benchmarks (for a Rust-specific leaderboard)

Research date: 2026-12-16. Scope: methodology only (task design, grading, contamination, statistics, fairness, agentic repair, failure modes). Sources are primary where possible; secondary summaries are flagged.

## Q1. How do existing benchmarks work (task count, source, grading, single-shot vs agentic, feedback retries, metrics, publication)?

### Takeaway
The relevant designs fall into three groups. Function-level single-shot work (MultiPL-E/HumanEval-Rust) is saturated and contaminated. Exercise-level work with one test-feedback retry (Aider Polyglot, 30 Rust tasks) is the model closest to a small volunteer Rust leaderboard. Repo- and agent-level work (SWE-bench family, Rust-SWE-bench, Terminal-Bench, ProgramBench) is realistic but costly and noisy. Rust-specific benchmarks (CRUST-Bench, RustEvo2, Rust-SWE-bench) all grade with `cargo build` plus `cargo test`. None of the ones I checked use Miri or Clippy as a scoring signal, which is a gap a new leaderboard could fill.

### Cited Findings
**Aider Polyglot (Dec 2024)**
- 225 Exercism exercises in C++ 26, Go 39, Java 47, JavaScript 49, Python 34 and Rust 30. They are the hardest of 697 problems: seven models attempted all 697, and the 225 kept were solved by 3 or fewer of them (258 problems that all seven solved were excluded) — [aider.chat](https://aider.chat/2024/12/21/polyglot.html)
- Motivation was saturation. The old benchmark's top scores passed 80% (Sonnet 84.2% = 112/133 Python), and new models gained only 1–2 problems over previous records. The new design aimed for top scores between about 5% and 50% — [aider.chat](https://aider.chat/2024/12/21/polyglot.html)
- Two attempts: if the first try fails, the model sees the unit-test results and tries again. The score is the percentage of exercises passing all hidden tests after attempt 2 — [Epoch AI](https://epoch.ai/benchmarks/aider-polyglot)
- The leaderboard also reports "percent using correct edit format" (diff vs whole) per model — [aider.chat](https://aider.chat/2024/12/21/polyglot.html)

**LiveCodeBench (2024–2025, ICLR 2025)**
- Problems come from LeetCode, AtCoder and Codeforces contests. Each is tagged with its release date, so a model can be scored only on problems released after its training cutoff. It has four scenarios: code generation, self-repair, test-output prediction and code execution — [livecodebench.github.io](https://livecodebench.github.io/); [arXiv 2403.07974](https://arxiv.org/html/2403.07974v2)
- release_v6 covers May 2023 to April 2025 with 1,055 problems (from a fork README, not verified against the official repo). Scores can be computed over a chosen date window (`--start_date/--end_date`) — [GitHub fork](https://github.com/GOTOIA/livecodebench)
- Time limits cause pass@1 to vary by less than 0.5 points between runs, per the repo — [GitHub](https://github.com/abacusai/LiveCodeBench)

**SWE-bench Verified / Multilingual / Pro**
- SWE-bench Multilingual has 300 tasks from 42 repos in 9 languages. Rust has 43 tasks (C 30, C++ 12, Go 42, Java 43, JS/TS 43, PHP 43, Ruby 44). Claude 3.7 Sonnet with SWE-agent resolved 43% — [swebench.com/multilingual](https://www.swebench.com/multilingual); [leaderboard](https://swebench.com/multilingual-leaderboard.html)
- Verified has 500 tasks. OpenAI stopped reporting it in February 2026 (see Q3/Q6) — [OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)

**Rust-SWE-bench (ICSE 2026, arXiv Feb 2026)**
- 500 issue-resolution tasks from 34 Rust repos. It follows the SWE-bench Verified protocol, with manual checks of issue quality, fail-to-pass integrity and solution leakage. The paper notes that earlier sets had only 43 Rust tasks (SWE-bench Multilingual) and 239 (Multi-SWE-bench) — [arXiv 2602.22764](https://arxiv.org/abs/2602.22764)
- Results: OpenHands + Claude 3.7 Sonnet 21.2%, SWE-agent + Claude 3.7 15.0%. The authors' RustForger agent reached 28.6% (Claude 3.7) and 16.4% (o4-mini). Repository-wide structure comprehension accounts for 43.7% of errors — [arXiv 2602.22764](https://arxiv.org/abs/2602.22764)

**Terminal-Bench 2.0 (Nov 2025 release; arXiv Jan 2026; ICLR 2026)**
- 89 tasks chosen from 229 candidates. Each task has an instruction, a Dockerfile, a test suite and an oracle solution, and three experienced reviewers verified every task. Frontier agents solve under 65%; small models score about 15% — [arXiv 2601.11868](https://arxiv.org/abs/2601.11868v1); [tbench.ai](https://www.tbench.ai/news/announcement-2-0)
- Tasks run in the Harbor harness: containerized, with the verifier run inside the container using pinned dependencies — [DeepWiki (third-party)](https://deepwiki.com/laude-institute/terminal-bench-2/2.1-harbor-framework-integration)
- Terminal-Bench 2.1 modified 26 of the 89 tasks (about 29%) to fix bugs, timeouts and resources, and to resist reward hacking. Community submissions are closed for 2.1 — [GitHub terminal-bench-2-1](https://github.com/harbor-framework/terminal-bench-2-1)

**MultiPL-E / HumanEval-Rust**
- The 164 HumanEval problems are translated to Rust and other languages. The paper reports pass@1 at temperature 0.2 from 200 completions per problem. The tutorial uses 20 completions, which it calls adequate for estimating pass@1 — [arXiv 2208.08227](https://arxiv.org/pdf/2208.08227); [MultiPL-E tutorial](https://nuprl.github.io/MultiPL-E/tutorial.html)

**DevQualityEval (Symflower)**
- A multi-language eval (Go, Java, Ruby, Rust). Its test-generation tasks require compiling tests with 100% coverage. Rust was added in v1.1 with 120 Rust cases. Scores are percentages from a proprietary weighting that includes brevity and cost, and v1.0 scored results with and without static code repair separately — [Symflower v1.1 Rust blog](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/); [GitHub](https://github.com/symflower/eval-dev-quality); [leaderboard](https://symflower.com/en/products/devqualityeval-leaderboard/)
- In v1.1, GPT-4o topped the Rust ranking at 99.77%, which means the Rust set is saturated — [Symflower](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/)

**CRUST-Bench (2025)**
- 100 C repos, each with hand-written safe-Rust interfaces and Rust tests. A task succeeds only if the output matches the interface, builds and passes all tests. Prompts forbid `unsafe` — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)

**RustEvo2 (Mar 2025)**
- 588 API-change tasks (380 std, 208 from 15 crates) covering Rust 1.71 to 1.84, with 2,574 tests. Grading uses version-specific toolchains, a static check that the required API is used, and dynamic tests. Metrics are Pass@1, API Usage Accuracy and test coverage. Tasks are generated by an LLM pipeline (EvoEval), and 85.7% of generated programs were valid without manual fixes — [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)
- Top result: Claude 3.7 Sonnet 65.3% Pass@1. Average by change type: stabilizations 65.8%, signature changes 58.2%, deprecations 40.4%, behavioral changes 38.0% — [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)

**ProgramBench (Meta et al., May 2026; ICML 2026)**
- 200 tasks in which an agent must rebuild a program from its executable and docs, ranging from small CLIs to FFmpeg, SQLite and PHP. Tests come from agent-driven fuzzing. Best model: 95% of tests passed on only 3% of tasks, and no task was fully solved — [arXiv 2605.03546](https://arxiv.org/pdf/2605.03546)
- With internet access, up to 36% of strong-model runs were flagged by a 9-judge LM panel for looking up source code — [Snorkel BenchTalks](https://snorkel.ai/blog/benchtalks-john-yang-programbench/)

### Inferences
- The Aider-style "single shot plus one retry with test output" design suits a Rust leaderboard best. It is cheap, deterministic to grade, and the retry captures how well a model reads diagnostics.
- Report results both with and without repair (as DevQualityEval and CRUST-Bench do) rather than one blended number.
- Miri (UB detection), Clippy (lint count) and an `unsafe` ban would make the benchmark distinctively Rust. Use them as separate pass/fail gates or secondary metrics, not folded silently into a single score.
- Saturated sets (HumanEval-Rust, the DevQualityEval Rust cases) show what to avoid: aim for a top score of about 30–60% at launch.

### Gaps
- No primary methodology for "HumanEval-Rust" as a standalone benchmark was retrieved; MultiPL-E's Rust split is the usual reference.
- The DevQualityEval Rust scoring formula is not public.
- Terminal-Bench's own reviewer criteria were not retrieved.

## Q2. Contamination control: what works, and what is feasible for a small volunteer project?

### Takeaway
Two methods are proven and cheap: date-windowing (LiveCodeBench) and continuously generated tasks from new upstream changes (RustEvo2). Both expose cutoff effects of about 15–30 points. Public static repo benchmarks become contaminated within one to two years (SWE-bench Verified). A volunteer project should combine a public, date-stamped rolling set with a small private held-out set and canary strings.

### Cited Findings
- LiveCodeBench found a "stark drop" in DeepSeek, GPT-4o and Codestral performance on problems released after mid/late 2023, while GPT models stayed stable. Scoring only post-cutoff problems is its main defense — [arXiv 2403.07974](https://arxiv.org/html/2403.07974v2); [livecodebench.github.io](https://livecodebench.github.io/)
- RustEvo2: Pass@1 averaged 56.1% on APIs from before the training cutoff versus 32.5% after, without API documentation. With API info it was 70.9% versus 41.4%. RAG on post-cutoff tasks raised scores from 34.9% to 48.4% (ground-truth docs: 57.7%) — [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)
- OpenAI (Feb 2026): all frontier models tested could reproduce gold patches or verbatim problem details for some SWE-bench Verified tasks. GPT-5.2 solved 31 "nearly impossible" tasks, apparently by recalling release notes. OpenAI recommends private, password-protected benchmark data plus canary strings — [OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)
- ProgramBench: when agents had internet access, up to 36% of strong-model runs looked up source code. Tool access is itself a contamination vector that needs monitoring — [Snorkel](https://snorkel.ai/blog/benchtalks-john-yang-programbench/)
- RustEvo2 regenerates tasks automatically as new Rust versions ship, but it publishes no refresh schedule; the released dataset is a 1.71–1.84 snapshot — [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)

### Inferences
- A practical recipe for a Rust leaderboard:
  - Date-stamp every task by source (a crate release, a new stable Rust API from the 6-weekly release cycle, or a new issue).
  - Show scores filtered to "tasks after the model's cutoff" (LiveCodeBench style).
  - Keep about 20–30% of tasks private, run by maintainers only, and report the public-vs-private gap as a contamination signal.
  - Embed a canary GUID in every public task file.
- Rust's six-week release train is a natural refresh source for new API tasks, as RustEvo2 shows.
- If agents get web access, block crates.io and GitHub source lookups for the task's own repo, or log and audit them.

### Gaps
- No primary source was retrieved on Scale SEAL's private leaderboards or the SWE-bench private split, so I can't confirm details or numbers.
- I found no evidence on how well canary strings actually work (whether labs filter them).

## Q3. Statistical rigor: task counts, repeats, confidence intervals, known critiques

### Takeaway
Differences under about 3 points between models are unreliable even on 500-task benchmarks. Single runs vary by 2–6 points, and infrastructure alone can shift scores by up to 6 points. Publish CIs or SEs, use paired comparisons, run multiple seeds, and fix and publish resource limits.

### Cited Findings
- Miller (Anthropic, Nov 2024) recommends the CLT standard error of the mean, clustered SEs when tasks are grouped (clustered SEs were up to about 3x naive SEs, e.g. DROP), paired differences when comparing models, and reporting the SE in parentheses together with question and cluster counts — [arXiv 2411.00640](https://arxiv.org/pdf/2411.00640); [Anthropic](https://www.anthropic.com/research/statistical-approach-to-model-evals)
- "On Randomness in Agentic Evals" ran 10 independent runs of 6 agent configurations on SWE-bench Verified. Single-run pass@1 varied by 2.2–6.0 points depending on which run was picked. The authors recommend estimating pass@1 from multiple runs per task — [arXiv 2602.07150](https://arxiv.org/html/2602.07150v1)
- Anthropic infrastructure noise (Feb 5, 2026), Terminal-Bench 2.0:
  - The most- versus least-resourced setups differed by 6 points (p<0.01).
  - Infra errors were 5.8% at 1x resources, 2.1% at 3x and 0.5% uncapped.
  - On SWE-bench, 5x RAM gave +1.54 points.
  - Recommendations: treat leaderboard gaps under 3 points with skepticism (naive binomial CIs alone span 1–2 points), specify a guaranteed allocation plus a hard kill limit, report them, and run on multiple days — [Anthropic](https://www.anthropic.com/engineering/infrastructure-noise)
- Epoch AI: the scaffold has the single biggest effect. Switching scaffolds changes SWE-bench Verified scores by up to 11 points for GPT-5 and 15 points for Kimi K2 Thinking — [Epoch AI](https://epoch.ai/gradient-updates/why-benchmarking-is-hard)
- Broken tasks:
  - SWE-bench Verified: 59.4% of 138 audited hard tasks were flawed. Of those audited tasks, 35.5% had overly narrow tests that reject correct fixes, 18.8% had overly wide tests that check unspecified behavior, and 5.1% had other problems — [OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)
  - SWE-bench Pro: about 30% of 731 tasks are broken (27.4% per the automated pipeline, 34.1% per human review). OpenAI retracted its own recommendation to adopt it — [OpenAI, Jul 8 2026](https://openai.com/index/separating-signal-from-noise-coding-evaluations)
- Saturation: SWE-bench Verified's state of the art rose only from 74.9% to 80.9% in six months, attributed partly to contamination — [OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/). Aider retired its 133-task Python benchmark once top scores passed 80% — [aider.chat](https://aider.chat/2024/12/21/polyglot.html)
- MultiPL-E uses 20–200 samples per problem at T=0.2 to estimate pass@1 — [MultiPL-E](https://nuprl.github.io/MultiPL-E/tutorial.html)

### Inferences
- My own binomial calculation (not from a source), at p≈0.5, gives these 95% CI half-widths: n=100 → ±9.8 points; n=200 → ±6.9; n=300 → ±5.7; n=500 → ±4.4; n=1000 → ±3.1.
- Paired comparisons on the same tasks shrink these considerably, because model results are positively correlated.
- A volunteer leaderboard with 200–400 tasks should:
  - Run at least 3 seeds per model.
  - Show bootstrap 95% CIs (resample tasks, clustered by source crate).
  - Mark models whose CIs overlap as statistically tied (rank bands rather than a strict rank order).
- Expect around 30% of tasks to be flawed unless every task is human-verified (the SWE-bench Pro and Verified audits). Run every reference solution through the grader, and have a second person review tasks that no model solves.

### Gaps
- No source gave a precise minimum task count for a given ranking resolution; the numbers above are my own calculation.
- Epoch AI's exact run counts and error-bar method were not found.

## Q4. Prompt fairness: system prompts, reasoning effort, tools, token limits, refusals, timeouts and API errors

### Takeaway
The evidence shows that harness choices (scaffold, resources, edit format, token limits) move scores by 2–15 points, often more than the gaps between models. Fix them, publish them, and separate infra failures from model failures.

### Cited Findings
- Scaffold choice changes scores by up to 11–15 points (Epoch AI). Treat the harness as a controlled variable — [Epoch AI](https://epoch.ai/gradient-updates/why-benchmarking-is-hard)
- Resource configuration should be treated like prompt format or temperature, as a controlled, reported variable. Up to 6% of tasks failed from pod errors during calibration — [Anthropic](https://www.anthropic.com/engineering/infrastructure-noise)
- Aider reports edit-format compliance per model, because a model can fail by breaking the output format rather than by writing wrong code — [aider.chat](https://aider.chat/2024/12/21/polyglot.html)
- CRUST-Bench lists incomplete or unimplemented code from output-token truncation as a major failure class. Token limits therefore change measured Rust ability — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)
- CRUST-Bench's SWE-agent test pass rate was 14% at a $1 budget, 32% at $2 and 21% at $4. The cost cap materially changes results and is non-monotonic — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)

### Inferences
- Use the same system prompt and task prompt for every model, and the same token and cost budget or a generous fixed cap.
- Run each model at its vendor-default reasoning effort and list effort as part of the model ID (e.g. "model-X (high)"), as separate leaderboard rows.
- Retry API, network and 5xx errors up to N times without counting them. Count refusals, empty output and truncation as failures, and publish their rates per model.
- Report cost and tokens per solved task.

### Gaps
- I did not retrieve a primary source documenting Aider's or LiveCodeBench's exact handling of refusals or API errors, or their reasoning-effort conventions.

## Q5. Agentic mode: should compiler-error repair loops be included? Does feedback change rankings?

### Takeaway
Yes, as a separate track. Three rounds of compiler feedback roughly double build rates on CRUST-Bench, and test feedback raises test pass rates by 2–3x. Rankings do reorder between single-shot and repair modes, so report both.

### Cited Findings
CRUST-Bench Table 4 (build% / test%, single-shot → compiler repair r=3 → test repair r=3):

| Model | Single-shot | Compiler repair r=3 | Test repair r=3 |
|---|---|---|---|
| o3 | 35/19 | 68/31 | 63/48 |
| Claude Opus 4 | 43/22 | 78/29 | 65/40 |
| o1 | 32/15 | 69/28 | 54/37 |
| Claude 3.7 Sonnet | 26/13 | 54/23 | 49/32 |
| GPT-4o | 18/7 | 52/18 | 42/22 |
| Gemini 1.5 Pro | 11/3 | 35/11 | 30/14 |
| Open 32B models | about 0 | about 0 | about 0 |

Source: [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)

- Ranking flip: Claude Opus 4 leads single-shot tests (22 vs 19), but o3 leads both repair modes (31 vs 29; 48 vs 40). Test repair lowered build rates for most models by 5–20 points — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3) (derived from the table; the paper does not state the ranking change explicitly)
- The dominant Rust errors are type mismatches and borrow-checker/lifetime/mutability errors, the class that rustc feedback targets — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)
- SWE-agent with Claude 3.7 reached 32% tests, equal to simple test repair and better than its 13% single-shot. A full agent scaffold added little over a plain repair loop — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3)
- RustEvo2: supplying API documentation or RAG adds about 13.5–23 points on post-cutoff tasks. That is context rather than compiler feedback, but it shows "information access" modes reshape scores — [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)
- Aider Polyglot uses one retry with test output as its standard protocol — [Epoch AI](https://epoch.ai/benchmarks/aider-polyglot)
- LiveCodeBench reports self-repair as a separate scenario — [livecodebench.github.io](https://livecodebench.github.io/)

### Inferences
- Recommended tracks:
  - (a) Single-shot pass@1.
  - (b) A repair loop of up to 3 rounds with rustc/cargo diagnostics, and optionally failing test names. CRUST-Bench's r=3 and Aider's 2 attempts are the precedents.
- Also publish build rate separately from test pass rate, plus rounds-to-success.
- Withhold test source code in repair mode (show only failure messages) to avoid overfitting to the tests. Test repair in CRUST-Bench trading build rate for test rate hints at overfitting behaviour.

### Gaps
- Evidence on more than 3 rounds is missing from what I retrieved.
- No source directly measured Clippy or Miri feedback loops.

## Q6. Known failure modes to avoid

### Takeaway
The recurring failures are broken or over-narrow tests, contamination of public static sets, saturation within one to two years, harness and infra confounders, reward hacking, and closed scoring formulas. Each has a cheap mitigation.

### Cited Findings
- Flawed tests: 59.4% of audited hard SWE-bench Verified tasks and about 30% of SWE-bench Pro tasks are broken. Narrow tests (35.5%) were the top category — [OpenAI Feb 2026](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/); [OpenAI Jul 2026](https://openai.com/index/separating-signal-from-noise-coding-evaluations)
- Contamination of public repo-derived tasks (verbatim gold patch recall) — [OpenAI](https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/)
- Saturation: Aider's old benchmark passed 80%, and the DevQualityEval Rust top score is 99.77% — [aider.chat](https://aider.chat/2024/12/21/polyglot.html); [Symflower](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/)
- Post-release fixes: Terminal-Bench 2.1 modified 26 of 89 tasks, including fixes for reward hacking — [GitHub](https://github.com/harbor-framework/terminal-bench-2-1)
- Fuzz-generated tests can encode obscure behaviour not derivable from the spec (ProgramBench critique) — [Snorkel/LessWrong via search](https://snorkel.ai/blog/benchtalks-john-yang-programbench/)
- Infra and scaffold confounders of 2–15 points — [Anthropic](https://www.anthropic.com/engineering/infrastructure-noise); [Epoch AI](https://epoch.ai/gradient-updates/why-benchmarking-is-hard)
- Proprietary scoring weights (DevQualityEval) reduce reproducibility — [Symflower leaderboard](https://symflower.com/en/products/devqualityeval-leaderboard/)
- Internal inconsistencies in papers: CRUST-Bench's text names o1 the best single-shot model at 15% while its table shows 22%. RustEvo2 gives conflicting behavioral-change numbers (38.0 vs 42.1). Automate result-table generation — [arXiv 2504.15254](https://arxiv.org/html/2504.15254v3); [arXiv 2503.16922](https://arxiv.org/html/2503.16922v1)

### Inferences
- Checklist for the Rust leaderboard:
  - Validate every task with an oracle solution in CI.
  - Make sure tests check behaviour, not implementation (and are reviewed by a second person).
  - Version the task set (vN.M) with a changelog.
  - Pin toolchains (rust-toolchain.toml, Cargo.lock, Miri nightly date) and use offline vendored crates.
  - Publish container CPU/RAM limits.
  - Publish all raw transcripts and grader logs.
  - Use open scoring code.
  - Run anti-reward-hacking checks: tests are read-only, and flag `#[cfg(test)]` tampering, `unsafe`, `std::process::exit`, and edits to the test harness.
  - Retire or refresh the set when the top score exceeds about 80%.

### Gaps
- No direct evidence was retrieved on vendors gaming specific leaderboards (e.g. the Llama 4 LMArena controversy). That would need a separate search.
