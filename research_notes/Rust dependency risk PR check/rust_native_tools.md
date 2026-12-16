# Rust-native dependency-risk tools and PR-level Cargo.lock risk diffs (status as of 2026-12-14)

Method note: star counts, last push, archive flag, license and latest release were pulled from the GitHub REST API (`gh api repos/...`) on 2026-12-14. crates.io data came from the crates.io search API on the same day. lib.rs returned HTTP 502, so its health signals are listed as a gap.

## Q1. Tool-by-tool landscape (what each checks, diff-aware, PR comments/annotations, CI, maintenance, stars, license)

### Takeaway
The established Rust tools (cargo-deny, cargo-audit, cargo-vet, cargo-crev, cargo-unmaintained, cargo-supply-chain, cargo-geiger, cargo-outdated, udeps/machete) all scan the whole dependency graph. None of them posts a PR comment that summarizes only the crates a PR changed. cargo-vet is the only big tool whose model is built around the delta: it only asks for audits of new or changed versions. The official RustSec `audit-check` action is now archived and marked end-of-life.

### Cited Findings

**Summary table (GitHub API, observed 2026-12-14)**

| Tool | Repo | Stars | Latest release | Archived | License |
|---|---|---|---|---|---|
| cargo-deny | EmbarkStudios/cargo-deny | 2,530 | 0.22.3 (2026-12-03) | no | Apache-2.0 (API reports Apache-2.0) |
| cargo-deny-action | EmbarkStudios/cargo-deny-action | 200 | v2.1.5 (2026-11-27) | no | Apache-2.0 |
| cargo-vet | mozilla/cargo-vet | 1,024 | v0.10.5 (2026-12-11) | no | Apache-2.0 / MIT dual |
| cargo-crev | crev-dev/cargo-crev | 2,345 | v0.27.1 (2026-04-12) | no | Apache-2.0 (API) |
| cargo-audit (rustsec monorepo) | rustsec/rustsec | 2,018 | most recent tag platforms/v4.4.1 (2026-12-04); repo pushed 2026-12-14 | no | NOASSERTION (Apache-2.0/MIT in practice, unverified via API) |
| audit-check action | rustsec/audit-check | 83 | v2.0.0 (2024-09-23) | **YES (archived)** | MIT |
| rustsec/actions (cargo-audit-install) | rustsec/actions | 1 | n/a | no | none listed |
| actions-rust-lang/audit | actions-rust-lang/audit | 19 | v1.2.7 (2026-01-05) | no | MIT |
| cargo-unmaintained | trailofbits/cargo-unmaintained | 104 | v2.1.0 (2026-08-04) | no | AGPL-3.0 |
| cargo-supply-chain | rust-secure-code/cargo-supply-chain | 358 | 0.3.8 on crates.io (2026-10-15); no GitHub release object | no | Apache-2.0 (API) |
| cargo-geiger | geiger-rs/cargo-geiger (redirect from rust-secure-code) | 1,672 | geiger-0.14.0 (2026-10-12) | no | none reported by API |
| cargo-outdated | kbknapp/cargo-outdated | 1,431 | v0.20.0 (2026-11-23) | no | MIT |
| cargo-udeps | est31/cargo-udeps | 2,158 | v0.1.61 (2026-04-29) | no | NOASSERTION |
| cargo-machete | bnjbvr/cargo-machete | 1,425 | v0.10.1 (2026-11-15) | no | MIT |
| cargo-auditable | rust-secure-code/cargo-auditable | 894 | v0.7.8 (2026-11-25) | no | Apache-2.0 (API) |
| cargo-scan | PLSysSec/cargo-scan | 50 | 0.3.0 on crates.io (2026-10-29) | no | MIT |
| cargo-sbom | psastras/sbom-rs | 51 | 0.10.0 on crates.io (2025-06-17) | no | MIT |
| diff.rs | xfbs/diff.rs | 139 | pushed 2026-11-23 | no | MIT |
| cargo-aprz | microsoft/ox-tools (monorepo) | 37 (whole monorepo) | 1.2.2 on crates.io (2026-10-30) | no | MIT |
| cargo-lockdiff | davidrjonas/cargo-lockdiff | 11 | 0.5.0 on crates.io (2025-04-17) | no | MIT |
| GitHub dependency-review-action (not Rust-native, for comparison) | actions/dependency-review-action | 942 | pushed 2026-12-10 | no | MIT |

Sources: [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), [cargo-deny-action](https://github.com/EmbarkStudios/cargo-deny-action), [cargo-vet](https://github.com/mozilla/cargo-vet), [cargo-crev](https://github.com/crev-dev/cargo-crev), [rustsec](https://github.com/rustsec/rustsec), [audit-check](https://github.com/rustsec/audit-check), [rustsec/actions](https://github.com/rustsec/actions), [actions-rust-lang/audit](https://github.com/actions-rust-lang/audit), [cargo-unmaintained](https://github.com/trailofbits/cargo-unmaintained), [cargo-supply-chain](https://github.com/rust-secure-code/cargo-supply-chain), [cargo-geiger](https://github.com/geiger-rs/cargo-geiger), [cargo-outdated](https://github.com/kbknapp/cargo-outdated), [cargo-udeps](https://github.com/est31/cargo-udeps), [cargo-machete](https://github.com/bnjbvr/cargo-machete), [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable), [cargo-scan](https://github.com/PLSysSec/cargo-scan), [sbom-rs](https://github.com/psastras/sbom-rs), [diff.rs](https://github.com/xfbs/diff.rs), [ox-tools](https://github.com/microsoft/ox-tools), [cargo-lockdiff](https://github.com/davidrjonas/cargo-lockdiff), [dependency-review-action](https://github.com/actions/dependency-review-action)

**Per-tool details**

- **cargo-deny** checks advisories (RustSec: vulnerabilities, unmaintained, unsound, yanked), licenses, bans/duplicates and sources. It scans the full graph and is not diff-aware. Output formats include SARIF; several 2026 issues are about SARIF and GitHub output: #820 "SARIF report not accepted by GitHub" (open, 2026-01-02), #831 "Add support for the GitHub output format" (open, 2026-03-09; SARIF upload doesn't work for private repos on Free/Pro plans, so the issue asks for workflow-command annotations instead), and #946/#947 (Dec 2026, SARIF paths and descriptions). PR #924 (2026-11) made `advisories.unmaintained` default to workspace scope. — [#831](https://github.com/EmbarkStudios/cargo-deny/issues/831), [#820](https://github.com/EmbarkStudios/cargo-deny/issues/820), [#946](https://github.com/EmbarkStudios/cargo-deny/issues/946), [#947](https://github.com/EmbarkStudios/cargo-deny/issues/947), [#924](https://github.com/EmbarkStudios/cargo-deny/pull/924)
- **cargo-deny-action** runs cargo-deny in CI and fails the check. Its README never mentions annotations, comments, SARIF, summaries or diffs. Issue #10, "Use github actions annotations for warnings", has been open since 2019-12-20. — [cargo-deny-action #10](https://github.com/EmbarkStudios/cargo-deny-action/issues/10)
- **cargo-audit / rustsec/audit-check**: the README now opens with "END-OF-LIFE: this action is completely unsupported" and points users to `rustsec/actions/cargo-audit-install`. The repo is archived. While it was active, it created a GitHub Check (status check) with advisories, opened issues only on cron runs, and could not create Checks on PRs from forks (it fell back to stdout). It never posted PR comments. Its "diff-awareness" was only a `paths:` trigger on Cargo.toml/Cargo.lock; it still audited the whole lockfile. — [audit-check README](https://github.com/rustsec/audit-check)
- **rustsec/actions `cargo-audit-install`** only installs cargo-audit (cargo-binstall support merged 2026-12-14). It has no reporting layer. — [rustsec/actions PRs](https://github.com/rustsec/actions/pull/6)
- **actions-rust-lang/audit** runs cargo audit, writes a job summary, and can open an issue per vulnerability. It audits the full lockfile and posts no PR comment. — [README](https://github.com/actions-rust-lang/audit)
- cargo-audit open wishlist: #1756 "Generate the report in more than one format" (2026-11-15). — [rustsec #1756](https://github.com/rustsec/rustsec/issues/1756)
- **cargo-vet** checks that every third-party crate version has been audited by a trusted entity (your own audits or imported ones). It is diff-aware by design: delta audits cover version bumps, and CI fails only on unaudited new or changed versions. It does not score maintenance or bus factor, and it posts no PR comments. A GitHub bot for certifying audits was proposed in #330 ("cargo vet certify github bot workflow") and #151 ("Best strategy for integrating with a dependabot workflow", from pyca/cryptography); both are still open. — [cargo-vet README](https://github.com/mozilla/cargo-vet), [#330](https://github.com/mozilla/cargo-vet/issues/330), [#151](https://github.com/mozilla/cargo-vet/issues/151)
- **cargo-crev** is a distributed web of trust of code reviews. It is a local CLI with no PR integration, and the last release was 2026-04-12. A search of its tracker for "bus factor" returned 0 issues. — [cargo-crev](https://github.com/crev-dev/cargo-crev)
- **cargo-unmaintained (Trail of Bits)** uses heuristics: the repo is archived, the package isn't a member of its named repo, or it depends on an incompatible version over a year old while its repo has had no commit for over a year. It auto-identifies 178 of the 258 (68%) active RustSec unmaintained advisories (as of 2026-12-08). Options include `--fail-fast` and experimental `--json`. It is full-graph, not diff-aware, and has no PR integration. License is AGPL-3.0, which matters if you plan to embed it as a library. — [README](https://github.com/trailofbits/cargo-unmaintained)
- **cargo-supply-chain** lists crates.io publishers, authors and contributors across the dependency graph (subcommands `publishers`, `crates`, `json`). It is the closest existing "who do you trust / bus factor" data source. It is not diff-aware and has no CI or PR integration. Trail of Bits publishes a wrapper crate, `supply_chain` (0.2.0, 2026-08-29; repo has 2 stars). — [cargo-supply-chain README](https://github.com/rust-secure-code/cargo-supply-chain), [trailofbits/supply_chain](https://github.com/trailofbits/supply_chain)
- **cargo-geiger** counts `unsafe` usage across the graph. **cargo-outdated** lists newer versions. **cargo-udeps** and **cargo-machete** find unused deps. **cargo-auditable** embeds the dependency list in binaries. **cargo-sbom** generates SBOMs. None of these assesses risk deltas or posts PR comments. — repos in the table above
- **cargo-scan (PLSysSec)** audits Rust crates for side effects and capabilities. It has 50 stars and 0.3.0 was released 2026-10-29. It is a CLI with no PR integration. — [cargo-scan](https://github.com/PLSysSec/cargo-scan)
- **cargo-aprz (Microsoft ox-tools)** is a 2025–2026 newcomer. It "appraise[s] the quality of Rust dependencies" by collecting many metrics: `crate.owners`, `community.repo_contributors`, open issues and PRs, release and commit frequency, advisories, docs, code coverage, and trustworthiness. It supports user-written `[[eval]]`/`[[high_risk]]` expressions for CI gating, and reports go to console, HTML, CSV, Excel or JSON. Its README has no diff or base-vs-head mode and no PR comment feature. It is the closest to a multi-signal risk scorer, but it is full-graph. — [cargo-aprz README](https://github.com/microsoft/ox-tools/tree/main/crates/cargo-aprz)
- **diff.rs** renders source diffs between two crate versions in the browser. It has no risk scoring. cargo-lockdiff and cargo-ddd link to it. — [diff.rs](https://github.com/xfbs/diff.rs)
- **cargo-dependency-inventory** and **cargo-tree-diff**: searches of GitHub and crates.io found no project by these names. — (searches on GitHub API and crates.io, 2026-12-14)
- **GitHub dependency-review-action** is not Rust-native but is the main incumbent. It is diff-aware: it compares dependency changes in the PR using the dependency graph. It has `comment-summary-in-pr` (always/on-failure/never), `show-openssf-scorecard` (default true) for the dependencies the PR changed, and `warn-on-openssf-scorecard-level` (default 3). It covers vulnerabilities, licenses and OpenSSF Scorecard. It has no Rust-specific checks for RustSec unmaintained or unsound, yanked crates, crates.io owner changes or publisher count. — [README](https://github.com/actions/dependency-review-action)

### Inferences
- Only cargo-vet among the established Rust tools is natively delta-oriented, and it answers "has this been audited?", not "is this risky?".
- The archiving of rustsec/audit-check leaves no maintained official RustSec action with reporting beyond installation. actions-rust-lang/audit (19 stars) partly fills the gap.
- Because cargo-unmaintained is AGPL-3.0, a permissively licensed new tool should reimplement its heuristics rather than link to it.

### Gaps
- lib.rs crate-health signals (e.g., its "unmaintained"/"deprecated" markers, owner info) could not be checked: lib.rs returned HTTP 502 on 2026-12-14.
- The GitHub Marketplace web UI was not searched directly. The GitHub repository search API was used as a proxy, with the queries "cargo.lock diff", "lockfile diff comment", "dependency diff rust", "cargo dependency review", "unmaintained crates", "crate bus factor" and "rust supply chain pull request". Marketplace-only listings may have been missed.
- The rustsec/rustsec license reports as NOASSERTION in the API, and the cargo-geiger license is not reported. Neither was verified from LICENSE files.
- cargo-deny's exact current GitHub annotation support (e.g., `--format github`) was not verified beyond issue #831 still being open.

## Q2. Does ANY tool already post a PR comment summarizing the risk of Cargo.lock changes?

### Takeaway
Yes, partially. One small 2026 project, **Booyaka101/rust-symbol-audit** (GitHub Action on the Marketplace, 2 stars, v3.6.1 released 2026-10-25, MIT), posts a sticky PR comment on Cargo.lock changes with per-crate risk findings. It focuses on capability creep and provenance, not maintenance or bus factor. Several other tools post plain Cargo.lock version diffs with no risk data, or cover only npm. No widely adopted tool posts a combined "unmaintained / single-maintainer / RustSec / yanked / stale / ownership-change" delta comment for Rust.

### Cited Findings

**Closest match: rust-symbol-audit** (repo created 2026-07-19; 2 stars, 0 forks on 2026-12-14; MIT; Marketplace listing "rust-symbol-audit")
- "On PRs that change `Cargo.lock`, for every crate whose version changed it runs five checks, merges them into one sticky PR comment." — [README](https://github.com/Booyaka101/rust-symbol-audit)
- Its five lanes are: (1) a diff of v0-demangled `.rlib` symbols for new sensitive APIs; (2) compile-time surface (new or changed build.rs, proc-macro, `links=`); (3) the dependency tree, meaning newly pulled-in crates with build-script heuristics, crate age and download count, typosquat detection (edit distance 1 to an existing dependency), and no-source-repository flags; (4) provenance via the crates.io API: "published by a different account than before", no source repo, **yanked**, deleted from the registry, published within the last 24h (`min-publish-age-hours`); (5) advisories via OSV.dev (RustSec). — [README](https://github.com/Booyaka101/rust-symbol-audit)
- It is stateful: sign-offs live in `.rust-symbol-audit/reviews.toml`, and it imports cargo-vet `audits.toml` certifications as sign-offs. It has a `fail-on` gate. — [README](https://github.com/Booyaka101/rust-symbol-audit)
- The README cites a "2026-08-20 supply-chain attack on arrayref" (a Rust blog post link) as motivation. I did not independently verify that blog post. — [README](https://github.com/Booyaka101/rust-symbol-audit)
- Demo PR: [rust-symbol-audit-demo #1](https://github.com/Booyaka101/rust-symbol-audit-demo/pull/1)
- It does NOT cover unmaintained/archived repos, single-maintainer or bus-factor checks, staleness (time since last release or commit), or RustSec "unmaintained" informational advisories as a distinct category. Its README lists only OSV vulnerabilities. — inferred from the five-lane list in the [README](https://github.com/Booyaka101/rust-symbol-audit)

**Plain Cargo.lock diff tools with no risk data**
- **cargo-lockdiff** (davidrjonas, 11 stars, last push 2025-04-17, MIT) prints a Markdown table of NEW, REMOVED and changed crates with crates.io and diff.rs links. It is a CLI and has no built-in PR comment, though users can pipe the output into one. — [README](https://github.com/davidrjonas/cargo-lockdiff)
- **cargo-depdep** (notpeter, 0 stars, pushed 2026-11-30, MIT) diffs Cargo.lock, npm and Ruby lockfiles against the default branch as Markdown. Its `--security` flag "list[s] fixed security advisories before the table". It is a CLI with no PR comment. — [README](https://github.com/notpeter/cargo-depdep)
- **cargo-ddd** (HaronK, 16 stars, pushed 2026-01-21, Apache-2.0) generates GitHub or diff.rs diff links for every dependency update, to support review against supply-chain attacks. It does no risk scoring. — [README](https://github.com/HaronK/cargo-ddd)
- **lockdiff** (your-tools, 8 stars, archived because it moved to Codeberg) is a git textconv for Cargo.lock. — [README](https://github.com/your-tools/lockdiff)
- **ferrous-systems/cargo-review-deps** (56 stars, last push 2019) and **jnaulty/cargo-diff** (1 star, 2020, "highlight risk signals in reviews of dependency updates") are dormant earlier attempts. — [cargo-review-deps](https://github.com/ferrous-systems/cargo-review-deps), [cargo-diff](https://github.com/jnaulty/cargo-diff)
- **capscan** (poglesbyg, 0 stars, crates.io 0.4.0 on 2026-07-31, Apache-2.0) diffs a crate's capability surface (unsafe, FFI, process, network, fs, build scripts) between two versions. It is a CLI and has no PR comment. — [README](https://github.com/poglesbyg/capscan)

**PR-comment lockfile actions that cover npm only, not Cargo**
- **acus9345/lockfile-diff-action** (2 stars, pushed 2026-12-12, MIT) keeps one sticky comment with added, removed and upgraded packages, major-bump flags, install size, and merge-base comparison. It supports npm, pnpm, Yarn and Bun only. — [README](https://github.com/acus9345/lockfile-diff-action)
- **lockfiles/diff-action** (1 star, pushed 2026-12-12, MIT) posts a sticky PR comment for npm, pnpm, yarn and bun lockfiles only. — [README](https://github.com/lockfiles/diff-action)

**Multi-ecosystem maintenance scanners with crates.io support, not diff-aware**
- **deaddeps** (RetroNyym, 1 star, npm package, MIT) supports npm, PyPI and crates.io and reads Cargo.lock. It classifies DEAD, UNMAINTAINED, STALE and HEALTHY, shows "single maintainer" and yanked status, and has `--fail-on dead` for CI. It is a full scan with no PR comment. It is written in JS, not Rust. — [README](https://github.com/RetroNyym/deaddeps)

**Non-Rust incumbent**
- **actions/dependency-review-action** posts a PR comment that covers only the dependencies the PR changed, with vulnerability, license and OpenSSF Scorecard data. It is generic and has no Rust-specific signals. — [README](https://github.com/actions/dependency-review-action)

### Inferences
- The proposed tool's unique angle against rust-symbol-audit is maintenance and governance risk: unmaintained or archived status, single maintainer or bus factor, staleness, RustSec unmaintained/unsound advisories, plus owner changes and yanked crates, which overlap with rust-symbol-audit. rust-symbol-audit focuses on malicious-code and capability risk, needs to build old and new crates (heavy CI), and has almost no adoption (2 stars). It still proves the concept and overlaps on yanked, publisher change and advisories, so it should be positioned against explicitly, or treated as a complement.
- Combining cargo-unmaintained-style heuristics, cargo-supply-chain-style publisher data and cargo-aprz-style metrics into a diff-only PR comment appears unclaimed among Rust-native tools as of 2026-12-14.
- The npm-only lockfile-diff actions (both pushed 2026-12-12) show active 2026 interest in this UX pattern. A Cargo-specific version with risk data is a natural extension, and these could become competitors if they add Cargo support.

### Gaps
- rust-symbol-audit's real-world adoption (dependents, Marketplace installs) is unknown. Only stars and forks were observed.
- I did not check whether cargo-aprz has an undocumented compare mode. The README grep found no "diff", "lock" or "pull request" feature terms (only metric names).

## Q3. Gaps and complaints in issue trackers (PR comments, diff mode, bus factor)

### Takeaway
Issue trackers show long-standing unmet demand for GitHub-native output (annotations or PR feedback) from cargo-deny and its action, and for GitHub bot or PR workflows from cargo-vet. I found no bus-factor feature requests in these trackers, and no explicit diff-mode request in cargo-deny or cargo-audit.

### Cited Findings
- cargo-deny-action #10, "Use github actions annotations for warnings" (open since 2019-12-20), suggests annotating Cargo.toml in the diff. — [link](https://github.com/EmbarkStudios/cargo-deny-action/issues/10)
- cargo-deny #831, "Add support for the GitHub output format" (open, 2026-03-09): SARIF upload is unusable for private repos on Free/Pro plans, so the issue asks for workflow-command annotations visible in "Files changed". — [link](https://github.com/EmbarkStudios/cargo-deny/issues/831)
- cargo-deny #820, "Bug: SARIF report not accepted by GitHub" (open, 7 comments). — [link](https://github.com/EmbarkStudios/cargo-deny/issues/820)
- cargo-deny #770 (open, 2025-06-03) says maintaining `bans.skip` for 100+ duplicates is painful and proposes a generated `deny.lock` baseline. That amounts to a request for baseline or diff semantics, where only new problems are flagged. — [link](https://github.com/EmbarkStudios/cargo-deny/issues/770)
- cargo-deny #662 (open), "Transitive issues should be able to be handled differently to direct issues." — [link](https://github.com/EmbarkStudios/cargo-deny/issues/662)
- cargo-deny #429 (open since 2022), "Add cargo-vet check". — [link](https://github.com/EmbarkStudios/cargo-deny/issues/429)
- cargo-vet #330 (open, 8 comments) proposes a GitHub bot: "cargo-vet fails in ci and spits out json … this triggers some sort of bot event to … post a co[mment]". — [link](https://github.com/mozilla/cargo-vet/issues/330)
- cargo-vet #151 (open): pyca/cryptography says the dependabot-plus-cargo-vet workflow is a "big ergonomics hit" and asks for approving audits via a PR comment. — [link](https://github.com/mozilla/cargo-vet/issues/151)
- cargo-vet #554 (open), "FR: Web frontend for cargo vet certify". — [link](https://github.com/mozilla/cargo-vet/issues/554)
- rustsec #1756 (open, 2026-11-15), a wishlist item for multiple report formats in a single cargo-audit run. — [link](https://github.com/rustsec/rustsec/issues/1756)
- rustsec/audit-check had a known limitation: it cannot create Checks on fork PRs because of token permissions. — [README](https://github.com/rustsec/audit-check)
- cargo-supply-chain's recent issues are maintenance items (e.g., #117, a crates.io CSV header change broke `update`, fixed in 0.3.8 on 2026-10-15). No feature requests for CI or PR were found. — [#117](https://github.com/rust-secure-code/cargo-supply-chain/issues/117)
- A search of cargo-crev's tracker for "bus factor" returned 0 results. — (GitHub issue search API, 2026-12-14)

### Inferences
- Fork-PR token permissions are a recurring pain point (audit-check). A new Action needs a `pull_request_target` or `workflow_run` pattern, or must degrade to job summaries, to comment on fork PRs safely.
- Demand exists for "flag only what's new" (cargo-deny #770, cargo-vet's delta model) and for GitHub-native feedback (#10, #831, #330). A diff-only PR comment addresses both.

### Gaps
- cargo-unmaintained's issue tracker is dominated by bot PRs (914 items). I did not find, and did not search deeply for, user requests there for diff or PR modes.
- Reddit, users.rust-lang.org and Zulip discussions were not covered within the tool-call budget.
