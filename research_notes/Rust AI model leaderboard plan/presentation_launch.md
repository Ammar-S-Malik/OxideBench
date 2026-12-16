# Presentation and Launch Playbook for an Open-Source Rust-Coding AI Leaderboard

Research date: 2026-12-16. Star counts were read from the GitHub REST API (`api.github.com/repos/<owner>/<repo>`) on 2026-12-16.

## Presentation: how leading leaderboards display results, and what gets praised or criticized

### Takeaway
The most-cited independent coding leaderboard (Aider) is a plain static docs page. It has a sortable table (model, % correct, cost, command, edit format). Every row expands into full run metadata (commit hash, tool version, tokens, seconds per case, error counts), which makes runs reproducible and credible. The best-known criticism of leaderboards (LMArena, "The Leaderboard Illusion") is about opaque private testing and score retraction. Transparency and fixed, published rules are therefore the main things that build trust.

### Cited Findings
- **Aider page.** The Aider LLM Leaderboard ranks models on the "polyglot" benchmark: 225 Exercism exercises in C++, Go, Java, JavaScript, Python and Rust. The main table has six columns: model, percent correct, cost, command, correct edit format, and edit format. It is sorted by percent correct. — [Aider leaderboards](https://aider.chat/docs/leaderboards/)
- **Aider row drill-down.** Each row expands ("View Select Detail") to show:
  - run directory, test-case count and date
  - model name, edit format, commit hash, and reasoning effort or thinking tokens
  - pass rates for attempt 1 and attempt 2, and percent of well-formed responses
  - error, malformed and "user asks" counts; lazy comments, syntax and indentation errors, exhausted context windows, and test timeouts
  - prompt and completion tokens, seconds per case, total cost, and the exact aider command and version

  The page links separate "Contributing results" and "Benchmark notes" pages. It was last updated on 2025-11-20. — [Aider leaderboards](https://aider.chat/docs/leaderboards/)
- **Aider limits.** The leaderboard page has no step-by-step rerun instructions. Reproducibility comes from the recorded command, commit hash and version in each row. — [Aider leaderboards](https://aider.chat/docs/leaderboards/)
- **Why Simon Willison praises Aider.** He calls the polyglot leaderboard "one of my favourite independent benchmarks for LLMs, partly because it focuses on code." He also praises the maintainer as "very responsive at evaluating new models." — [Simon Willison, 2025-02-25](https://simonwillison.net/2025/Feb/25/aider-polyglot-leaderboard/); [tag page](https://simonwillison.net/tags/aider/)
- **LiveBench.** It presents itself as "contamination-free" and refreshes questions regularly; a third-party aggregator calls it monthly. Its current leaderboard columns are Overall, Agentic, Design, Coding, Browser Use, Data Analysis, Research, Reasoning, plus a cost-per-successful-task column. — [livebench.ai](https://livebench.ai/); [llmbenchmark.ai aggregator](https://llmbenchmark.ai/benchmarks)
- **SWE-bench site.** It has variant tabs (Verified, Multimodal, Multilingual, Lite, Full), a "Bash Only" option, a "Compare results" control, and separate Submit, Docs and Paper pages. SWE-bench Multilingual is the variant that includes Rust repositories. — [swebench.com](https://www.swebench.com/); [codingfleet 2026 article noting Multilingual is the only published benchmark with Rust repos and model scores](https://codingfleet.com/blog/best-ai-models-rust-coding-2026/)
- **Criticism of LMArena.** "The Leaderboard Illusion" (Singh et al., Cohere Labs, AI2, Princeton, Stanford and others; NeurIPS 2025) makes three main claims:
  - Undisclosed private testing let some providers test many variants and retract bad scores. One provider tested 27 private variants before publishing one.
  - Data access was unequal across providers.
  - Model removals were not transparent.

  Its recommendations: forbid score retraction and disclose private testing. LMArena rejected the conclusions, saying its policies had been public since 2024. — [arXiv 2504.20879](https://arxiv.org/abs/2504.20879); [Simon Willison commentary](https://simonwillison.net/2025/Apr/30/criticism-of-the-chatbot-arena/); [The Decoder](https://the-decoder.com/popular-ai-benchmark-lmarena-allegedly-systematically-favors-large-providers-study-claims/)
- **Existing Rust-specific boards (competitors).**
  - **DevQualityEval v1.1 (Symflower).** Published a Rust deep-dive ranking 123 LLMs, averaging 5 runs per model, and headlined that "GPT-4.1 Nano is the best LLM for Rust coding." — [Symflower blog](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/)
  - **Limbochat "AI Coding Benchmark: Systems Languages".** Covers Go and Rust and requires code to compile, run and pass strict unit tests. — [limbochat](https://limbochat.pages.dev/benchmark)
  - **RustEvo².** Version-aware Rust API evolution benchmark. — [alphaxiv](https://www.alphaxiv.org/benchmarks/sun-yat-sen-university/rustevo2)
  - **Gusanidas/rust-bench.** Checks only that code compiles. — [rust-bench](https://gh.r-mj.com/Gusanidas/rust-bench)
- **Community response to Aider's Rust coverage.** An r/LocalLLaMA thread on local models for Rust pointed people to Aider's polyglot leaderboard as the reference for Rust. — [r/LocalLLaMA mirror](https://reddit.birdcat.cafe/r/LocalLLaMA/comments/1jv14ff/anyone_use_a_local_model_for_rust_coding)

### Inferences
- **A static site is enough.** Aider shows that a static site (for example GitHub Pages or a docs generator) reading results files from the repo is enough to become the reference board. An app or backend is not needed for credibility.
- **Columns to copy.** Copy Aider's per-row fields: exact command, harness commit, model id, date, tokens, cost, seconds per case, and failure-mode counts. Add Rust-specific failure modes: compile error, borrow-checker error, clippy warnings, test failure, timeout. This is a differentiator over pass/fail-only boards.
- **Uncertainty.** Publish confidence intervals or the mean and spread over several runs. DevQualityEval's 5-run average is a precedent. Show a visible benchmark version or changelog when tasks change, because LiveBench and SWE-bench both separate variants or versions.
- **Pre-empt "Leaderboard Illusion"-style criticism.** Publish a policy covering who can submit, whether vendors can pre-test, and that results are never retracted. Keep all raw logs public.

### Gaps
- **Pages not fetched in detail.** I did not fetch LiveCodeBench, Terminal-Bench, Artificial Analysis or Epoch AI. So the following are not verified here: time-window sliders (LiveCodeBench), latency and speed columns (Artificial Analysis), confidence intervals and data downloads (Epoch), and task drill-downs (Terminal-Bench).
- **Results storage.** I did not confirm the exact storage format for any board. From memory, Aider keeps results in YAML under `aider/website/_data/`, but this is unverified in this session.
- **SWE-bench.** The table columns and the submission process (believed to be a PR to the SWE-bench/experiments repo) were truncated in the fetch and are unverified.

## GitHub star counts of comparable repos and drivers of growth

### Takeaway
Most benchmark repos land between about 200 and 2,000 stars. Only SWE-bench (about 6.3k) and Terminal-Bench v1 (about 2.6k) are well above that. Aider's polyglot-benchmark repo has just 232 stars even though the leaderboard is famous, because the attention goes to the parent tool (Aider, about 50k). A Rust-only leaderboard reaching 1k+ stars would put it in the top tier of benchmark repos.

### Cited Findings (all observed 2026-12-16 via the GitHub API)

| Repo | Stars | Created |
|---|---|---|
| Aider-AI/polyglot-benchmark | 232 | 2024-12-22 |
| Aider-AI/aider (parent tool) | 50,487 | 2023-05-09 |
| LiveCodeBench/LiveCodeBench | 983 | 2024-03-12 |
| LiveBench/LiveBench | 1,364 | 2024-06-12 |
| SWE-bench/SWE-bench | 6,344 | 2023-10-04 |
| laude-institute/terminal-bench (now redirects to harbor-framework/terminal-bench-1) | 2,635 | 2025-01-17 |
| harbor-framework/terminal-bench (successor repo) | 1,283 | 2026-01-25 |
| nuprl/MultiPL-E | 325 | 2022-07-25 |
| bigcode-project/bigcode-evaluation-harness | 1,063 | 2022-08-09 |
| evalplus/evalplus | 1,851 | 2023-04-15 |
| symflower/eval-dev-quality (DevQualityEval) | 187 | 2024-03-28 |
| lmarena/arena-hard-auto (now Arena-OSS/arena-hard-auto) | 1,090 | 2023-11-04 |
| GhabiX/Rust-SWE-Bench | 19 | (from GitHub search) |

Source: [GitHub REST API](https://api.github.com/repos/SWE-bench/SWE-bench). The same endpoint pattern was used for each repo. Rust-SWE-Bench came from [GitHub repo search](https://api.github.com/search/repositories?q=rust%20swe-bench&sort=stars).

- **Growth driver: an independent "trusted reviewer" voice.** Simon Willison repeatedly relayed Aider polyglot results for new model launches:
  - DeepSeek-V3 preview at 48.4% (2024-12-25)
  - Codestral 25.01, "the only other independent benchmark result I've seen" (2025-01-13)
  - Claude 3.7 Sonnet taking first place at 64.9% (2025-02-25)
  - Grok 4 at 80%, fourth place (2025-07)

  In each case the maintainer ran the new model quickly, sometimes using early API access. — [Simon Willison aider tag](https://simonwillison.net/tags/aider/); [X post](https://x.com/simonw/status/1943832834596385184)
- **Third-party mirrors.** Many aggregators republish Aider polyglot results (llm-stats, benchmarklist, llmboard, developersdigest), which spreads the board's reach. — [llm-stats](https://llm-stats.com/benchmarks/aider-polyglot); [developersdigest](https://www.developersdigest.tech/benchmarks/aider-polyglot)

### Inferences
- **Stars and influence are different things.** Aider's benchmark repo has few stars but high influence. Stars tend to come from (a) an accompanying arXiv paper (SWE-bench, EvalPlus, LiveCodeBench, Terminal-Bench all have papers) or (b) the repo also being a usable harness people clone.
- **Implication for 1k+ stars.** Make the repo a runnable Rust eval harness (for example `cargo install`), not just a results site, and consider an arXiv write-up.
- **Speed matters.** Being the fastest credible source of a Rust score after each frontier model release is the reproducible growth mechanism Aider shows.

### Gaps
- **Vendor citations.** I found no vendor model card citing Aider polyglot within this session's sources. The Simon Willison page explicitly shows only independent runs. Vendor citations (for example Google Gemini 2.5 or DeepSeek release notes) are widely believed to have happened, but they are unverified here.
- **Star history.** No star-history time series was collected, so star growth cannot be tied to specific HN posts or papers. Star-history.com would be needed.

## r/rust rules, sentiment toward AI/LLM projects, and how to post

### Takeaway
I could not read the r/rust rules directly: Reddit blocked automated fetches, and the one aggregator page timed out. Third-party sources say r/rust removes low-effort or apparently AI-generated content at moderator discretion. The wider Rust community is visibly wary of AI content: the rust-lang/rust LLM policy (Aug 2026), a users-forum debate on banning unmarked AI posts (Oct 2026), and "AI slop" complaints. A launch post should be clearly human-written, technical, and transparent about methodology.

### Cited Findings
- **Aggregator report on r/rust rules.** An aggregator (rules read 2026-09-26) reports that r/rust rules do not explicitly mention self-promotion. It also reports that submissions appearing to contain AI-generated content may be removed under the "no low-effort content" rule. A different aggregator says posting your product is what gets removed. The two conflict. — [threadfox (search snippet)](https://threadfox.vip/rules/rust); [replyhey](https://www.replyhey.com/subreddits/rust); [saascity guide](https://saascity.io/where-to-promote-open-source-projects)
- **Rumoured ban requests.** A July 2026 commenter on an aggregator thread titled "So long r/rust, and thanks for all the Slop!" claimed that repeated requests asking mods to ban AI content were ignored. This is a single unverified claim. — [ysimulator thread](https://news.ysimulator.run/item/9417)
- **rust-lang/rust LLM policy.** Adopted 2026-08-05: LLMs may be used to analyze and review, but LLM-authored PRs, comments and docs are barred, and LLM-generated content must be disclosed. The blog notes earlier enforcement had been inconsistent and rules "were not published anywhere." — [Inside Rust blog](https://blog.rust-lang.org/inside-rust/2026/08/05/rust-langrust-is-adopting-an-llm-policy/); [Linuxiac](https://linuxiac.com/rust-adopts-official-policy-for-ai-generated-contributions/)
- **Users-forum debate.** An October 2026 thread proposes prohibiting unmarked AI-generated posts. One commenter says entirely LLM-generated content is already disallowed. — [users.rust-lang.org meta thread](https://users.rust-lang.org/t/update-forum-guidelines-rules-to-prohibit-posting-unmarked-ai-generated-post-content/143205)
- **Rewrites thread.** A long users-forum thread debates the "recent explosion in Rust rewrites and reimplementations with LLMs." — [users.rust-lang.org](https://users.rust-lang.org/t/recent-explosion-in-rust-rewrites-and-reimplementations-with-llms-thoughts/142939)
- **Prior engagement with LLM-on-Rust testing.** An r/rust post from October 2024, "We tried 8 different large language models…" on Rust generation, existed and drew comments; only the title was retrieved. — [redlib mirror](https://axebps-redlib.hf.space/r/rust/comments/1gbyov9/we_tried_8_different_large_language_models/ltpnj5a/?context=3)

### Inferences
- **Frame it around Rust itself.** Present the leaderboard as "which models actually write idiomatic, compiling, clippy-clean Rust," a useful measurement for skeptics, not as AI hype. Lead with methodology and failure analysis (borrow-checker errors, unsafe usage).
- **Write the post by hand.** Make sure it does not read as LLM-generated, and disclose any AI help used to build the site.
- **Engage in the comments.** Answer methodology critiques and avoid marketing tone.

### Gaps
- **Rules not read directly.** The verbatim r/rust rules, the sidebar, and the available flairs were not retrieved (blocked). The user should check https://www.reddit.com/r/rust/about/rules manually. A flair for project posts is believed to exist ("🛠️ project"), but this is unverified.
- **No reception data.** No upvote or comment data was found for specific r/rust AI-benchmark posts.

## This Week in Rust, users.rust-lang.org, and Discord/Zulip

### Takeaway
TWiR accepts PRs that edit the draft in `drafts/`, but the "Project/Tooling Updates" section no longer accepts PR submissions, and LLM-written articles are not accepted. The workable path is a human-written blog post (methodology or findings) submitted under "Observations/Thoughts" or "Rust Walkthroughs." The users forum has an Announcements category whose moderators have flagged falling announcement quality.

### Cited Findings
- **How to submit to TWiR.** Open a PR updating the relevant section of the next-issue draft in `drafts/`, or tag TWiR on Bluesky or Mastodon.
- **Categories.** Official, Foundation, Project/Tooling Updates, Newsletters, Research, Observations/Thoughts, Rust Walkthroughs, Miscellaneous.
- **Project/Tooling Updates no longer accepts PR submissions.**
- **Not accepted:** LLM-written articles (machine translation is allowed), rants, duplicates, paywalled content, and content requiring an email address.
- **Link style:** use the page title as link text, use the canonical URL, strip `utm_*` parameters, and add prefixes such as `[video]`.
- **The CFP-Projects section was removed (Issue #680).**

  — [rust-lang/this-week-in-rust README](https://github.com/rust-lang/this-week-in-rust)
- **users.rust-lang.org Announcements.** The category covers "announcements of any sort, project updates, meetups, etc." A moderator thread noted the category was getting "more and more posts" while "the quality went down." It floated requiring posts to explain what the project does and what problem it solves. — [Announcements category](https://users.rust-lang.org/c/announcements/6); [Announcement topic category thread](https://users.rust-lang.org/t/announcement-topic-category/142378)

### Inferences
- **What to post on the forum.** A forum announcement should state the problem (no trustworthy Rust-specific LLM leaderboard), the method, and the license, and link to the repo.
- **What to submit to TWiR.** A blog post titled like "What 30 LLMs get wrong about the borrow checker" fits the Observations/Thoughts or Research section.

### Gaps
- **Discord and Zulip.** I did not research etiquette for the Rust Discord or Zulip. Zulip is mainly for project teams and is generally not a venue for announcements, but this is unverified here.

## Hacker News Show HN, timing, and getting cited by influencers

### Takeaway
Show HN requires something people can try. It must not be a blog post or a landing page. Titles must begin with "Show HN," and asking friends to vote is forbidden. Being the fastest credible independent result after each major model release is what earned Aider repeated Simon Willison coverage.

### Cited Findings
- **Show HN rules.**
  - Posts are for things people can try. Avoid signups.
  - The work must be your own, non-trivial, and ready for users.
  - Blog posts, lists, and sign-up pages are not allowed; neither are minor version updates (a major overhaul may qualify).
  - The title must start with "Show HN."
  - New posts appear on /shownew and move to /show after a small points threshold.
  - Do not ask friends to upvote or comment.
  - Commenters are asked to be respectful and curious.

  — [HN Show HN guidelines](https://news.ycombinator.com/showhn.html)
- **Pattern behind Aider's citations.** Simon Willison repeatedly relayed Aider results within days of model launches, including runs using early API access (DeepSeek-V3). He valued the board's independence and the maintainer's responsiveness. — [Simon Willison aider tag](https://simonwillison.net/tags/aider/)

### Inferences
- **Show HN title.** Launch with something like "Show HN: Rust coding leaderboard for LLMs (open harness, all logs public)." The harness must be runnable, which also fits the rule against blog posts. Results posts for later model releases should be regular submissions, not Show HN, because minor updates don't qualify.
- **Timing.** Time the launch, or a big results update, to within 24 to 72 hours of a major frontier model release, with that model already evaluated.
- **Getting cited.** Make the result easy to quote: one headline number plus a chart image. Reach out to influencers with a concise result, not a request for promotion.

### Gaps
- **No front-page data.** I found no data on which benchmark Show HN posts reached the HN front page or on their point totals.

## Sustaining attention: re-runs, updates, badges, community contributions

### Takeaway
Evidence from Aider points to fast re-runs on each new model as the main sustain loop. Publishing each run's exact command, version and commit enables community-contributed results (Aider has a "Contributing results" page). Contamination-resistant refreshes (LiveBench) and benchmark versions or variants (SWE-bench) keep a board relevant over time.

### Cited Findings
- **Contributions and freshness.** Aider links a "Contributing results" page and records each run's aider version and commit, which lets third parties submit reproducible runs. Its entries span December 2024 to October 2025, and the page was updated in November 2025. — [Aider leaderboards](https://aider.chat/docs/leaderboards/)
- **Repeated coverage.** Simon Willison's coverage recurred over at least 7 months (Dec 2024 to Jul 2025) as new models were added. — [Simon Willison aider tag](https://simonwillison.net/tags/aider/)
- **Contamination-free refreshes.** LiveBench markets itself as contamination-free with regularly refreshed questions. — [livebench.ai](https://livebench.ai/)
- **Repeated runs.** DevQualityEval runs each model 5 times and publishes versioned releases (v1.1) with language-specific deep dives. — [Symflower blog](https://symflower.com/en/company/blog/2025/dev-quality-eval-v1.1-openai-gpt-4.1-nano-is-the-best-llm-for-rust-coding/)

### Inferences
- **Automate re-runs.** Set up CI or a scheduled job to evaluate new models as soon as they hit OpenRouter or vendor APIs. Post short results updates on X, Bluesky or Mastodon tagging the vendor.
- **Version the benchmark.** Use names like `v1.0` and `v1.1` with a CHANGELOG, and add a held-out or rotating "fresh tasks" split, for example tasks from crates published after a model's cutoff, to answer contamination critiques.
- **Badges.** Offer an embeddable SVG badge ("Rust-Bench: 72%"), for example via shields.io endpoint JSON, that vendors and model repos can paste.
- **Community tasks.** Accept task contributions via a PR template: a task spec, hidden tests, and a `cargo test` harness.

### Gaps
- **Badge adoption.** I found no evidence of any coding leaderboard whose embeddable badges were adopted by vendors. Badge effectiveness is unverified.
- **No hard numbers.** No quantitative data on how much each update or post contributed to stars or traffic.
