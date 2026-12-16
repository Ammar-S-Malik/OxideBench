# Community need: do Rust developers want dependency-risk visibility in code review?

Research date: 2026-12-14. Scope: community sentiment (forums, HN, Reddit), surveys, prominent voices, and counter-evidence. Evidence-strength labels: **[DATA]** = measured or quantitative; **[ANECDOTE]** = individual opinion or comment; **[OFFICIAL]** = Rust Project or Foundation primary source.

Overall caveat: I found plenty of evidence of **worry** about dependency trust, counts, and abandonment. I found **no** direct evidence of developers asking for a "Cargo.lock diff to risk summary in the PR comment" product. Nobody in the threads I read talked about how they review lockfile diffs today. The need is inferred from adjacent pain, not stated outright.

## Q1: What do r/rust, users.rust-lang.org, internals, and HN (2023–2026) say about vetting crates, dependency counts, and reviewing lockfile changes?

### Takeaway
Dependency count and trust is a recurring, high-engagement topic. The 2025 HN thread "Rust's dependencies are starting to worry me" is the largest 2025–2026 Rust dependency story on HN (424 points, 570 comments). People frame the problem as "supply chain trust and review ability" and say audit tools like cargo-vet and cargo-crev are good ideas that few people adopt. I found no thread that talks specifically about reviewing Cargo.lock diffs in PRs.

### Cited Findings
- **[DATA, engagement]** HN story "Rust's dependencies are starting to worry me" (vincents.dev), 2025-05-09: **424 points, 570 comments**. In the Algolia query (2024+ stories, >100 points, query "rust dependencies"), it is the only story about the dependency problem itself. — [HN 43935067](https://news.ycombinator.com/item?id=43935067); [HN Algolia query](https://hn.algolia.com/api/v1/search?query=rust%20dependencies&tags=story&numericFilters=created_at_i>1704067200,points>100)
  - **[ANECDOTE]** dathinab: "The problem of tons of LOC in dependencies is one of supply chain trust and review ability more then anything else." — [HN 43935067](https://news.ycombinator.com/item?id=43935067)
  - **[ANECDOTE]** okanat: "Dependency bloat is indeed a problem. Easy inclusion of dependencies is also a contributing factor." — same thread
  - **[ANECDOTE]** galangalalgol (a mitigation that already exists): "Use cargo-deny, pin the oldest version that does what you need and doesn't fail cargo deny." — same thread
  - **[ANECDOTE]** Xeoncross, contrasting Go's stdlib: "I don't have to personally spend time to vet it." — same thread
  - **[ANECDOTE, counter]** Aurornis pushed back on bloat claims about binary size: "Nobody is producing Rust binaries that hit 500MB or even 50MB from adding a couple simple dependencies." PoignardAzur said trimming features usually failed because the extra deps were "downstream of things we needed". — same thread
  - Note: I read only the first ~100k of ~365k characters of that thread, so the quotes above are a sample.
- **[ANECDOTE]** The r/rust thread for the same article (seen via a Redlib mirror): one commenter coming from C/C++ was surprised at how readily Rust devs pull in 50+ dependencies. Another counted about **524 entries in `cargo tree`** (about 682 with all targets) for their project. — [r/rust via Redlib mirror](https://redlib.hyperreal.coffee/r/rust/comments/1ki3kzj/rust_dependencies_scare_me/mrgih01/?context=3) (votes not visible)
- **[DATA, engagement]** Other HN dependency-adjacent stories, 2025–2026:
  - "Build a Database in Four Months with Rust and 647 Open-Source Dependencies" (2025-01-15): 130 points, 146 comments.
  - "GitHub shouldn't be a dependency for publishing Rust on crates.io" (2026-06-24): 204 points, 82 comments.
  - "Rust errors without dependencies" (2025-12-28): 59 points, 88 comments.
  - Source: [HN Algolia query](https://hn.algolia.com/api/v1/search?tags=story&query=rust%20dependency&numericFilters=created_at_i>1735689600,num_comments>40)
- **[DATA, negative signal]** An Algolia search for stories titled with "crates.io supply chain" since 2024 with >40 points returned **0 hits**. Supply-chain-specific stories in the Rust context do not reliably reach the HN front page under that phrasing. — [HN Algolia query](https://hn.algolia.com/api/v1/search?query=crates.io%20supply%20chain&tags=story&numericFilters=created_at_i>1704067200,points>40)
- **[ANECDOTE]** users.rust-lang.org thread "Yet another npm supply-chain attack. Is Cargo any safer?" (started 2025-09-09, about 19+ replies; views and likes not visible):
  - OP asomers: "`cargo-vet` is the best idea I've heard so far, but I think its uptake is low."
  - newpavlov called cargo-crev adoption "somewhat disappointing", and reducing dependencies "an obvious solution, but obviously not practical."
  - derspiny blamed the "widespread normalization of dependency graphs with exorbitant contributor counts."
  - kpreid described the tension where "To fix vulnerabilities, always update everything ASAP" leaves less attention for auditing each update.
  - simonbuchan: "all you can really do is make the easy path more work."
  - Nobody in the visible replies said how they review lockfile updates.
  - Source: [users.rust-lang.org](https://users.rust-lang.org/t/yet-another-npm-supply-chain-attack-is-cargo-any-safer/133766)
- **[ANECDOTE]** HN commenter (2024): "I think the dependency situation is pretty rough, and very few folks want to admit it." HN commenter (2025): "I like Rust-the-language, but I hate the Rust-dependencies situation." These are search-result titles only; I did not open them for full context. — [HN 41655235](https://news.ycombinator.com/item?id=41655235); [HN 42813158](https://news.ycombinator.com/item?id=42813158)
- **[ANECDOTE]** HN (2025) "From my experience abandoned repos is common in rust. Why is this?" — search-result title only, not opened. — [HN 45706665](https://news.ycombinator.com/item?id=45706665)
- **[ANECDOTE, counter]** An HN commenter argues C/C++ projects are just as complex but hide it through system package managers and vendoring. Another notes that adding a few common crates pulled in 28 transitive crates, several from the same authors. These are search snippets only. — [HN 48548730](https://news.ycombinator.com/item?id=48548730); [HN 49375526](https://news.ycombinator.com/item?id=49375526)
- **[ANECDOTE]** The sudo-rs team (memorysafety.org) cut dependencies because each one is another team to trust and another codebase to validate. — [memorysafety.org](https://memorysafety.org/blog/reducing-dependencies-in-sudo/)
- **[ANECDOTE]** Fuchsia's external-crate review guide notes that reviewing new crates and updates "takes considerable work" at their scale, with transitive dependencies as the main burden. — [Fuchsia review.md](https://fuchsia.googlesource.com/fuchsia/+/HEAD/docs/development/languages/rust/external_crates/review.md)
- **[OFFICIAL, context]** In 2023 Cargo changed its guidance and now encourages committing Cargo.lock more broadly. More repos therefore have lockfile diffs in PRs. — [Rust blog, 2023-08-29](https://blog.rust-lang.org/2023/08/29/committing-lockfiles/)
- Lockfile-review advice I found comes almost entirely from **vendor blogs**, not community or official guidance:
  - Safeguard: "run updates as their own pull request and review the lockfile diff".
  - Endor Labs: the lockfile can rewrite hundreds of lines of code no one on the team wrote.
  - Sources: [Safeguard](https://safeguard.sh/resources/blog/cargo-update-dry-run-preview-lockfile-changes); [Endor Labs](https://www.endorlabs.com/learn/how-to-review-dependency-changes-in-prs)

### Inferences
- Concern is real and broad, and engagement is high (570 HN comments). But it is mostly expressed as unease about dependency **counts** and **trust**, not as a request for PR-time reporting. A PR-comment tool would be a response to a latent need, not to a stated one.
- "Tools exist but uptake is low" (cargo-vet, cargo-crev) recurs. That points to setup and effort as the barrier, and fits a zero-config, informational PR comment better than a gatekeeping audit workflow.
- Vendors (Endor, Safeguard, Socket, StepSecurity) write about reviewing lockfile diffs. That suggests a commercial market sees demand, but it is not independent evidence of grassroots demand.

### Gaps
- Reddit coverage is weak. Web search returned almost no r/rust threads directly, only one mirror, and I could not see vote counts. A direct reddit.com search, e.g. "cargo vet", "cargo deny", "Cargo.lock review", "vet crate", is needed to quantify r/rust sentiment.
- internals.rust-lang.org: I found only an older "About supply-chain attacks" thread (2021) and did not open it. — [internals](https://internals.rust-lang.org/t/about-supply-chain-attacks/14038)
- I found no first-hand account of how teams actually review Cargo.lock diffs, whether they skim, rubber-stamp, or use tooling.

## Q2: What do surveys (State of Rust 2024/2025, "What we heard about Rust's challenges" 2026) say about crate trust and supply chain?

### Takeaway
The official surveys give little or no quantitative signal on supply-chain or crate-trust concerns in their public blog summaries. The 2026 Vision Doc "challenges" post names **crate trust and discovery** ("which crates can they trust") as a *universal* challenge, but with no quantification. That post has also been retracted.

### Cited Findings
- **[OFFICIAL, DATA]** The 2025 State of Rust Survey had 7,156 completed responses and ran 2025-11-17 to 2025-12-17. The blog summary has **no figures on supply-chain security, trust in crates, or dependency counts**. It notes a "slight uptick" in worry about "developer and maintainers support" (no percentage given) and urges companies to support "authors of Rust crates that you use in your projects." — [Rust blog, 2026-03-02](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results)
- **[OFFICIAL, qualitative]** The Vision Doc post "What we heard about Rust's challenges" (2026-03-20, Jack Huey) draws on about 70 interviews. It lists "Ecosystem crates" as a universal challenge: people struggle with "which crates can they trust, and which crates are just overall the 'best' for them." It does **not** discuss supply chain, vetting, or maintenance. — [Rust blog, 2026-03-20](https://blog.rust-lang.org/2026/03/20/rust-challenges)
  - **Caveat:** The post carries a retraction note. The original was retracted after readers objected to LLM-drafted prose. The author stands by the content but says it excluded specific quotes and is "much more biased" than typical Vision Doc output. Weight it accordingly. — same source
- **[OFFICIAL]** The 2024 State of Rust results exist ([Rust blog, 2025-02-13](https://blog.rust-lang.org/2025/02/13/2024-State-Of-Rust-Survey-results/)), but I did not find supply-chain-specific findings in them. Not verified in detail.

### Inferences
- Supply-chain and dependency trust is **not a headline concern** in official survey summaries. Headlines focus on complexity, compile times, and adoption. Dependency risk is a real but secondary pain point for the median respondent. It is likely more acute for security-conscious orgs and post-incident moments.

### Gaps
- The full 2025 survey PDF (59 pages) may contain a dependency- or supply-chain-related question. I could not access the chart data. Check the PDF for questions such as "number of dependencies" or "worries about the future."
- The JetBrains "State of Rust 2025" ([JetBrains blog](https://blog.jetbrains.com/rust/2026/02/11/state-of-rust-2025/)) was not checked for dependency questions.

## Q3: Have prominent Rust figures, blogs, or the Foundation called for such tooling?

### Takeaway
Prominent voices describe the **problem** (abandoned critical dependencies, trust, compromised maintainers) and push **registry-side** fixes (Trusted Publishing, a security tab, sandboxing, resolver policies). I found no prominent figure explicitly calling for a PR-time lockfile risk-diff tool. The August 2026 arrayref compromise is the strongest recent "why this matters" event.

### Cited Findings
- **[DATA]** 00f.net, "state of the rust ecosystem" (2025-10-17), analysed 200,650 crates. — [00f.net](https://00f.net/2025/10/17/state-of-the-rust-ecosystem/)
  - **45.2%** have not been updated in more than 2 years.
  - Among crates with more than 10k downloads, **38.6%** are potentially stale (inactive for more than 2 years).
  - **249 abandoned dependencies** among the top 1,000 most-downloaded crates, e.g. `static_assertions` (6.0 years inactive, 4.4B downloads), `fnv`, `hex`, `doc-comment`, `quickcheck`.
  - The author's framing: the real worry is critical dependencies that "underpin countless other crates but no longer receive maintenance."
  - The post makes **no explicit tooling recommendation** and reports no single-maintainer statistic.
- **[OFFICIAL, incident]** Rust blog, "Supply chain attack on arrayref" (2026-08-20). — [Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)
  - A compromised maintainer account republished `arrayref` (and `internment` and `append-only-vec`) with a malicious typosquat dependency, `proc-macro1`, whose build script fetched a payload.
  - The attacker also **yanked prior good versions**.
  - The official advice was to check the local cargo cache. The post does not mention Cargo.lock review or tooling.
- **[DATA]** Third-party coverage of the arrayref attack. — [The Hacker News](https://thehackernews.com/2026/08/rust-supply-chain-attack-puts-build.html); [Wiz](https://wiz.io/blog/rust-supply-chain-attack-on-arrayref-significant-overlap-with-dprk-campaigns)
  - arrayref has about 245M all-time downloads and 403 dependent crates.
  - Malicious versions were live for about 86–107 minutes.
  - The attacker created a GitHub account impersonating David Tolnay.
  - Wiz reports overlap with DPRK-linked campaigns (researcher assessment).
- **[OFFICIAL/registry]** crates.io shipped a **Security tab** (2026-01, reported 2026-01-27). — [Socket blog](https://socket.dev/blog/crates-security-tab-tightened-publishing-controls)
  - The tab shows RustSec advisories per version. It does not block installs or score crates.
  - The same release added Trusted Publishing for GitLab, a "Trusted Publishing–only" mode, publication timestamps in the index, and source line-count metrics.
- **[OFFICIAL]** The Rust Foundation technology report 2025 cites Alpha-Omega funding for Trusted Publishing, crate signing, and "vulnerability surfacing infrastructure". — [Rust Foundation technology report 2025 (PDF)](https://rustfoundation.org/wp-content/uploads/2025/08/technology-report-2025.pdf)
- **[ANECDOTE, prominent blogger]** jsbarretto, "Cargo security wishlist" (2026-07-28), wants:
  - proc macros and build scripts sandboxed by default;
  - maintainers able to say *why* a version was yanked ("I can't tell my users _why_ I yanked a version yet");
  - resolver policies, e.g. a publish-date window, or excluding low-download or low-"trust rating" crates ("I'd love to be able to tweak the dependency resolver to enforce dependency policies");
  - capability limits.
  - Not a PR-comment tool, but the same signals: age, popularity, trust, yank reasons. — [blog.jsbarretto.com](https://blog.jsbarretto.com/post/crates-io-security)
- **[ANECDOTE]** Trail of Bits (2025-09-24), "Supply chain attacks are exploiting our assumptions", on the implicit trust in `cargo add` and similar commands. Search snippet only. — [Trail of Bits](https://blog.trailofbits.com/2025/09/24/supply-chain-attacks-are-exploiting-our-assumptions/)
- **[Research]** Cargo Sherlock (UC Davis, arXiv 2512.12553, Dec 2025) proposes quantifying a "trust cost" for Rust crates. This shows academic interest in crate trust scoring. — [arXiv](https://arxiv.org/html/2512.12553v2)
- **[Context]** lib.rs (kornel) already shows cargo-vet and cargo-crev audit data in an "Audit" tab. — [LWN comment](https://lwn.net/Articles/1009661/)
- **[Context]** Tweede Golf frames dependencies as a "trust problem" plus a "burden problem". — [Tweede Golf](https://tweedegolf.nl/en/blog/104/dealing-with-dependencies-in-rust/)

### Inferences
- The signals the proposed tool would surface map closely onto what prominent voices are discussing:
  - staleness and abandonment (00f.net);
  - suspicious yanks and maintainer compromise (arrayref);
  - RustSec advisories (now on the crates.io Security tab);
  - trust and popularity filters (jsbarretto, Cargo Sherlock).
- The arrayref incident is a concrete example where a PR-time diff could have helped. The diff would have shown a new transitive crate (`proc-macro1`) appearing, a fresh publish, and prior versions yanked. That gives a strong motivating story. Caveat: the window was only about 90 minutes, so only lockfile updates generated in that window would have been affected.
- The crates.io Security tab and Trusted Publishing reduce some of the need, but they are registry-page features, not review-time features. That leaves the PR-time niche open.

### Gaps
- corrode.dev (Matthias Endler): I found no post on dependency vetting or trust. Not confirmed either way.
- kornel (lib.rs): I found no 2024–2026 blog post by kornel calling for such tooling. Only the existing lib.rs audit tab is documented.
- Rust Foundation security initiative: I did not find an explicit statement calling for PR or CI dependency-diff tooling.

## Q4: Counter-evidence: do existing tools suffice, or does nobody review lockfiles anyway?

### Takeaway
There is real counter-evidence:
- A credible view that cargo-deny is "sufficient for most teams".
- A prominent 2026 essay holding that users must audit their own dependencies with tools Rust already provides.
- Evidence that audit tools see low uptake, which cuts both ways.
- Some dismissals that the dependency "problem" is overblown.

### Cited Findings
- **[ANECDOTE/guide]** A Microsoft Rust training handbook says that for most teams cargo-deny provides sufficient protection, and that cargo-vet is most valuable for orgs with strict supply-chain requirements. — [Microsoft RustTraining](https://microsoft.github.io/RustTraining/engineering-book/ch06-dependency-management-and-supply-chain-s.html) (search summary; not opened in full)
- **[ANECDOTE, prominent]** purplesyringa, "No one owes you supply chain security" (2026-04-11): "you're responsible for auditing the crates you use", "Rust gives you all the tools for this", and "A quick check covers most simple attacks." This argues existing tools are adequate and that responsibility sits with users. It also implicitly supports making that user-side audit cheaper. — [purplesyringa.moe](https://purplesyringa.moe/blog/no-one-owes-you-supply-chain-security/)
- **[ANECDOTE]** Low uptake of existing audit tools: "cargo-vet ... I think its uptake is low" and cargo-crev adoption "somewhat disappointing". — [users.rust-lang.org](https://users.rust-lang.org/t/yet-another-npm-supply-chain-attack-is-cargo-any-safer/133766)
- **[ANECDOTE, noise]** A forum user reported cargo-deny false positives from disabled features that cannot be filtered automatically and must be hand-ignored. This was the only concrete noise complaint I found. — reported in search results aggregating [users.rust-lang.org](https://users.rust-lang.org/t/self-download-vs-certified-crates/140622). Attribution to this exact thread is not verified.
- **[ANECDOTE]** An LWN commenter argued cargo-vet gives "a false sense of security", partly for lacking transitive trust. — [LWN](https://lwn.net/Articles/897435) (2022, older)
- **[ANECDOTE, dismissive]** "hackers do not target Rust, so you shouldn't worry" (MOCKBA, Sept 2025). Superseded by the August 2026 arrayref attack. — [users.rust-lang.org](https://users.rust-lang.org/t/yet-another-npm-supply-chain-attack-is-cargo-any-safer/133766)
- **[ANECDOTE]** HN pushback that bloat concerns are overstated (binary size), and that C/C++ is just as complex but hidden. — [HN 43935067](https://news.ycombinator.com/item?id=43935067); [HN 48548730](https://news.ycombinator.com/item?id=48548730)
- **[DATA, ecosystem]** 00f.net says the ecosystem is "largely positive" and that many inactive crates are intentionally complete. A "stale" flag would therefore generate false positives on finished crates such as `static_assertions`. — [00f.net](https://00f.net/2025/10/17/state-of-the-rust-ecosystem/)

### Inferences
- The strongest counter-arguments are against **gatekeeping** and **noise**, not against **visibility**:
  - cargo-deny already covers advisories, yanks, licences and sources in CI.
  - "Stale" is a noisy signal in Rust, where many crates are done rather than abandoned.
  - A new tool must differentiate on its PR-comment delta UX and on signals cargo-deny lacks (bus factor, ownership changes, newly added transitive crates, suspicious yanks). It should not duplicate cargo-deny's advisory check.
- "Low uptake of cargo-vet and crev" can be read as weak demand, or as high setup cost. The data I found cannot tell these apart.

### Gaps
- I found no explicit "nobody reviews Cargo.lock in PRs" statement, and no data on how often lockfile diffs are reviewed. That would be a key validation question for user interviews.
- I found no quantified cargo-deny or cargo-vet adoption rate, e.g. GitHub code-search counts of `deny.toml` or `supply-chain/audits.toml`.
- I found no direct comparison of user satisfaction with existing GitHub-native features (Dependabot, dependency-review-action) for Rust.
