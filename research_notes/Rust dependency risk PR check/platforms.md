# General-purpose and commercial dependency/supply-chain platforms: coverage of Rust/Cargo pull requests (as of 2026-12-14)

Scope: whether existing platforms already post a PR comment or check showing the dependency-risk delta when Cargo.lock changes, which signals they show, and what they cost. Research used about 20 search/fetch calls. Platforms with no primary-source verification are listed under Gaps rather than reported as fact.

## Q1: Which platforms support Cargo/crates.io and run on PRs, and which signals do they show?

### Takeaway
Cargo/crates.io is now widely supported for **CVE/advisory scanning**: GitHub dependency review, Dependabot, OSV-Scanner, Trivy, Semgrep Supply Chain, Aikido, Endor Labs, Socket, Sonatype and, in limited form, Snyk all cover it. Only two tools put a native PR comment on a Cargo.lock change. GitHub's `dependency-review-action` covers vulns, licenses and OpenSSF Scorecard. Socket's GitHub App (Rust GA in January 2026) covers malware, typosquats and behavioural/maintainer alerts. Snyk's Rust support is notably weak: no SCM import, no `snyk test`, no license scanning.

### Cited Findings

**GitHub dependency review + `actions/dependency-review-action`**
- In 2022 GitHub added Rust to the Advisory Database (more than 400 Rust vulns, mostly sourced from RustSec), the dependency graph (`Cargo.toml` and `Cargo.lock`), the dependency review action, Dependabot alerts and Dependabot security updates. Announced 2022-06-06 — [GitHub blog](https://blog.github.com/security/supply-chain-security/github-brings-supply-chain-security-features-to-the-rust-community/)
- The current supported-ecosystems table lists Cargo with `Cargo.lock` as the recommended file and `Cargo.toml` as an additional file. Cargo is not marked for "static transitive dependencies", Dependabot graph jobs, or automatic dependency submission — [GitHub Docs: dependency graph supported ecosystems](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/dependency-graph-supported-package-ecosystems)
- Dependency review supports the same ecosystems as the dependency graph. It shows added, removed and updated dependencies with release dates, how many projects use each component, vulnerability data and license info. It appears in the PR "Files changed" tab. The action "is available for all public repositories" — [GitHub Docs: about dependency review](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/about-dependency-review)
- Action options:
  - `comment-summary-in-pr` takes `always`, `on-failure` or `never` (default `never`), needs `pull-requests: write`, and overwrites the previous comment.
  - `show-openssf-scorecard` defaults to `true` and shows Scorecard scores for changed dependencies.
  - `license-check` with `allow-licenses` and `allow-dependencies-licenses`.
  - `deny-packages` takes purls.
  - The current major version is v5 (node24 runtime). The repo has about 942 stars.
  — [actions/dependency-review-action](https://github.com/actions/dependency-review-action)
- Signals: vulns (GitHub Advisory DB), licenses, OpenSSF Scorecard. There is no maintenance, yanked, owner-change or malware-behaviour signal beyond the Scorecard score — same sources as above.

**Dependabot**
- Dependabot alerts and security updates for Rust have been available since 2022 — [GitHub blog](https://blog.github.com/security/supply-chain-security/github-brings-supply-chain-security-features-to-the-rust-community/)
- Community reports say version updates for a direct dependency can change both `Cargo.lock` and `Cargo.toml`. In shared-lockfile workspaces, a security update amounts to `cargo update -p <crate>` — [Rust users forum](https://users.rust-lang.org/t/best-practices-for-bumping-versions-in-cargo-toml/111565); [dependabot-core issue #9210](https://redirect.github.com/dependabot/dependabot-core/issues/9210)
- Dependabot opens update PRs. It does not comment on human PRs that change Cargo.lock.

**Renovate**
- Renovate reads `Cargo.toml` and updates `Cargo.lock`, with `update-lockfile` as the usual strategy. Lock-file maintenance is supported and delegates to Cargo. It uses the `crate` datasource. Extracted dependency types are `dependencies`, `dev-dependencies`, `build-dependencies` and `workspace.dependencies`. Docs are current to Renovate 45.x — [Renovate cargo manager docs](https://docs.renovatebot.com/modules/manager/cargo/)
- Like Dependabot, it is an update bot, not a reviewer of arbitrary PRs.

**Socket.dev**
- Rust/Cargo support was announced on 2025-07-31 (crate search first), moved to beta, then went GA in a blog post dated 2026-01-19. GA covers crates.io package pages, dependency analysis, SBOMs, single crates and full Cargo workspaces (feature flags, workspace inheritance), Cargo.toml-only projects, and "real-time scanning of pull requests" through the GitHub App. Git and path dependencies are unsupported and show as unresolved — [Socket blog: Rust GA](https://socket.dev/blog/rust-support-in-socket-is-now-generally-available); [Socket changelog](https://socket.dev/changelog/rust-support-now-available); [Socket blog: Rust beta](https://socket.dev/blog/rust-support-now-in-beta)
- The Socket GitHub App leaves a PR comment plus a check run when a newly added dependency is risky — [Socket for GitHub docs](https://docs.socket.dev/docs/socket-for-github)
- The alert catalogue lists Crates (Rust) among supported ecosystems. Maintenance and maintainer alerts include **Deprecated**, **Unmaintained**, **New author**, **Unstable ownership**, **Non-existent author**, and **Unpopular package** / **Trivial package**. Several other alerts are JS-only. The page did not make clear which maintenance alerts actually fire for crates. Cargo is listed under "Full Application Reachability" — [Socket alert types](https://docs.socket.dev/docs/issues-list)
- Pricing:
  - A free plan exists, with usage limits — [Socket FAQ](https://docs.socket.dev/docs/faq)
  - Public OSI-licensed open-source projects can request a free **Business**-plan upgrade by emailing support — [Socket blog: free Business plan for OSS](https://socket.dev/blog/free-business-plan-upgrades-for-open-source)
  - Third-party pages list Team at about $25 and Business at about $50 per developer per month. These figures are unverified against socket.dev/pricing — [toolradar](https://toolradar.com/tools/socket-dev/pricing)

**Snyk**
- Snyk Open Source support for Rust is "limited". It accepts CycloneDX/SPDX SBOMs with crates.io as the registry, via `snyk sbom test`. "SCM import and the standard CLI commands `snyk test` and `snyk monitor` are not available." API access needs Enterprise. "License scanning is not available for Cargo." Snyk Code for Rust (SAST) is Early Access and Enterprise-only — [Snyk docs: Rust](https://docs.snyk.io/supported-languages/supported-languages-list/rust)
- Result: no native Snyk PR check for Cargo.lock changes.

**OSV-Scanner (Google)**
- The official reusable workflow runs on PRs and reports only vulnerabilities **newly introduced** by the PR. It can upload SARIF, which needs `security-events: write` — [OSV-Scanner GitHub Action docs](https://google.github.io/osv-scanner/github-action); [google/osv-scanner-action](https://github.com/google/osv-scanner-action)
- Cargo.lock is scanned through `scan-args` (e.g. `--lockfile=...Cargo.lock`). That example is from a third-party guide — [oneuptime guide](https://oneuptime.com/blog/post/2026-07-23-osv-scanner-github-gitlab-ci/view)
- Output goes to SARIF/code-scanning annotations and job failure, not a dedicated maintenance summary comment (see first source).

**deps.dev (Google Open Source Insights)**
- The free API indexes Cargo/crates.io along with npm, PyPI, Maven and Go. It resolves dependency graphs with Cargo's algorithm and serves advisories and OpenSSF Scorecard info. Example endpoint pattern: `api.deps.dev/v3/systems/{system}/packages/{name}` — [Google Security Blog: deps.dev API](https://security.googleblog.com/2023/04/announcing-depsdev-api-critical.html?m=1); [deps.dev API docs](https://docs.deps.dev/api/v3alpha/index.html)
- deps.dev is a data source. It does not post PR comments.

**OpenSSF Scorecard**
- Scorecard grades a source **repository** (GitHub/GitLab), not a registry package, so scoring a crate requires mapping it to its repo first. Public results are in BigQuery (`openssf:scorecardcron.scorecard-v2_latest`) — [ossf/scorecard](https://github.com/ossf/scorecard)
- Scorecard is consumed in PRs indirectly through `dependency-review-action`'s `show-openssf-scorecard` — [actions/dependency-review-action](https://github.com/actions/dependency-review-action)

**Endor Labs**
- Rust is supported via `cargo metadata` with all features and supports workspaces. Requirements: commit Cargo.lock; an 8-core / 32 GB machine; macOS or Linux. There is **no call-graph (reachability) for Rust** and no Windows support. The Rust page does not cover PR comments or risk scores — [Endor Labs Rust docs](https://docs.endorlabs.com/scan/sca/rust)

**Phylum → Veracode**
- Phylum had a Cargo extension that queried the Phylum API before builds. Veracode acquired Phylum in January 2025, per a Veracode page about crates.io malware — [Veracode](https://www.veracode.com/?p=16663)

**Aikido**
- Aikido's SCA language table lists Rust (`Cargo.lock` / `Cargo.toml`) — [Aikido help: dependency scanning by language](https://help.aikido.dev/code-scanning/scanning-practices/support-for-dependency-scanning-by-language)

**Semgrep Supply Chain**
- Cargo is supported via `cargo.lock` — [Semgrep requirements and feature support](https://docs.semgrep.dev/semgrep-supply-chain/requirements-and-feature-support)
- A 2026 blog post says reachability now extends to Rust. An older docs page marked Rust "lockfile-only" — [Semgrep blog 2026](https://semgrep.dev/blog/2026/semgrep-supply-chain-extends-reachability-coverage-to-rust); conflicts with [older Semgrep supported-languages page](https://amarin-2025-05-20.dev2.semgrep.dev/docs/supported-languages)

**Trivy / Grype**
- Trivy parses Cargo.lock, including transitive deps. It reads the adjacent Cargo.toml to identify direct deps, excludes dev deps, and can scan cargo-auditable binaries — [Trivy Rust coverage docs](https://trivy.dev/docs/dev/coverage/language/rust/)
- Grype is said to cover similar ecosystems via Syft. This was not verified from Grype docs — [Safeguard comparison (third-party)](https://safeguard.sh/resources/blog/trivy-grype-vulnerability-scanner-comparison)

**JFrog Xray**
- Source-code SCA for Rust is "not currently available". Binary scanning is the primary method. Cargo.lock is read as a flat list only via Frogbot V3 — [JFrog Xray Rust docs](https://docs.jfrog.com/security/docs/xray-rust)

**Sonatype**
- Sonatype IQ Server has a "Rust application analysis" docs page. Contents were not fetched — [Sonatype IQ: Rust application analysis](https://help.sonatype.com/iqserver/analysis/rust-application-analysis); [Sonatype press release](https://www.sonatype.com/press-releases/sonatype-supports-secure-development-in-rust)

**Rust-specific adjacent tools spotted (not general platforms)**
- `cargo-scorecard` generates OpenSSF Scorecard results for a Rust repo's dependencies — [docs.rs cargo-scorecard](https://docs.rs/crate/cargo-scorecard/0.1.0/source/)
- `cargo-aprz` appraises the quality of Rust dependencies — [docs.rs cargo-aprz](https://docs.rs/cargo-aprz)
- Both are possible direct competitors and should be checked by whoever covers Rust-native tooling.

### Inferences
- **PR-comment-capable on Cargo.lock changes, natively:**
  - `dependency-review-action`: free for public repos, OSS, no account.
  - Socket GitHub App: SaaS, free for OSS on request.
- **PR check, but no rich comment:**
  - OSV-Scanner action: SARIF/annotations, free.
  - Endor, Semgrep, Aikido, Sonatype and Mend: all commercial SaaS. Their PR integrations are generic across ecosystems and not verified here for Rust.
- **Update bots, not reviewers:** Dependabot and Renovate.
- **Weak for Rust specifically:** Snyk (SBOM-only, no SCM import) and JFrog (binary-only).
- Commercial platforms generally lack public pricing. Endor, Semgrep, Sonatype, Mend and JFrog are enterprise-sales products; none were confirmed to have a free OSS tier for this use.

### Gaps
- **Mend:** Rust/Cargo support not verified, due to search budget.
- **StepSecurity:** Rust/Cargo support not verified, for the same reason. It is believed to focus on Actions runner hardening and an npm/PyPI package-cooldown feature, but this is unconfirmed.
- **Chainguard:** not verified. It is believed to focus on container images and Chainguard Libraries (Java/Python/JS); Rust is unconfirmed.
- **Aikido:** PR-comment behaviour for Rust and its free tier not verified.
- **Semgrep:** PR-comment behaviour for Rust and its free tier not verified.
- Star counts for osv-scanner, ossf/scorecard and Renovate were not fetched.
- Whether Dependabot PRs for Cargo include release notes and changelogs was not confirmed. GitHub's docs mention this generically, not per-ecosystem.
- Exact Socket alert coverage per ecosystem for crates was not confirmed (e.g. whether "Unmaintained" or "New author" fire for crates). The page is about 700 KB and only the first 100 KB was read.

## Q2: Does any platform already deliver a Rust PR comment covering maintenance, bus factor or ownership risk, not just CVEs?

### Takeaway
**Socket is the only general platform that comes close.** Its GitHub App posts PR comments and its alert catalogue includes Unmaintained, Deprecated, New author, Unstable ownership and Non-existent author, with Rust GA since January 2026. It is still unconfirmed which of those alerts fire for crates. GitHub's dependency-review-action provides a proxy maintenance signal via OpenSSF Scorecard (which includes a "Maintained" check), but no bus-factor, yanked or ownership-change signal. No platform found explicitly surfaces crates.io owner changes, yanked versions, or RustSec "unmaintained" informational advisories as a PR delta.

### Cited Findings
- Socket alert types include Unmaintained, Deprecated, New author, Unstable ownership and Non-existent author. Crates is a supported ecosystem, and some alerts are explicitly JS-only — [Socket alert types](https://docs.socket.dev/docs/issues-list)
- Socket posts the PR comment plus a check run for new risky dependencies — [Socket for GitHub docs](https://docs.socket.dev/docs/socket-for-github)
- dependency-review-action shows OpenSSF Scorecard for changed deps and can post a PR summary comment — [actions/dependency-review-action](https://github.com/actions/dependency-review-action)
- Scorecard measures repository practices, not maintainer count or crates.io ownership — [ossf/scorecard](https://github.com/ossf/scorecard)
- Snyk's Rust support has no SCM import and no license scanning — [Snyk docs: Rust](https://docs.snyk.io/supported-languages/supported-languages-list/rust)
- Endor's Rust page mentions no risk scores in PRs — [Endor Labs Rust docs](https://docs.endorlabs.com/scan/sca/rust)

### Inferences
- The proposed tool's differentiation is real but narrower than "nobody does this". Socket overlaps on maintainer and ownership alerts and PR comments. The open space is:
  - a free, no-account, OSS, self-hosted Action;
  - Rust-native signals (RustSec informational advisories, yanked versions, crates.io owners diff, publish-cadence staleness);
  - a lockfile-delta-focused summary.
- A thin OSS tool could combine deps.dev (Scorecard, advisories), the crates.io API (owners, yanked, versions) and the RustSec DB. Those are the same data sources the platforms use.

### Gaps
- No hands-on test of a Socket PR comment on a Rust repo was done. It is unknown whether Socket's maintainer alerts fire for crates or are npm/PyPI-only in practice.
- It is unknown whether Endor Labs' package "activity/popularity" scores are computed for crates.

## Q3: What do platforms miss for Rust specifically?

### Takeaway
Most platforms consume RustSec only through GitHub Advisory DB or OSV and focus on vulnerabilities. Rust-specific signals are mostly absent from general platforms: RustSec `informational = "unmaintained"` and `"unsound"` advisories, yanked versions, crates.io owner and team changes, and per-crate staleness. The data is free, and `cargo-audit` / `cargo-deny` already cover RustSec informational advisories and yanked crates locally.

### Cited Findings
- GitHub's Advisory DB Rust entries are "mostly sourced from RustSec". The announcement does not say whether informational (unmaintained/unsound) advisories are imported — [GitHub blog](https://blog.github.com/security/supply-chain-security/github-brings-supply-chain-security-features-to-the-rust-community/)
- cargo-audit has detected yanked crates since v0.11 — [Inside Rust blog](https://blog.rust-lang.org/inside-rust/2020/01/23/Introducing-cargo-audit-fix-and-more/)
- Socket does not support git or path dependencies for Rust — [Socket blog: Rust GA](https://socket.dev/blog/rust-support-in-socket-is-now-generally-available)
- Endor Labs has no Rust call graph — [Endor Labs Rust docs](https://docs.endorlabs.com/scan/sca/rust)
- Snyk has no Cargo license scanning — [Snyk docs: Rust](https://docs.snyk.io/supported-languages/supported-languages-list/rust)
- JFrog has no Rust source SCA — [JFrog Xray Rust docs](https://docs.jfrog.com/security/docs/xray-rust)
- Trivy skips dev dependencies in Cargo.lock — [Trivy Rust coverage docs](https://trivy.dev/docs/dev/coverage/language/rust/)
- Dependabot cannot update git `rev` pins, per community docs — [Anki dev docs](https://docs.ankiweb.net/developers/dependabot)
- GitHub's dependency graph does not mark Cargo for static transitive-dependency detection — [GitHub Docs: dependency graph supported ecosystems](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/dependency-graph-supported-package-ecosystems)

### Inferences
- It is likely, but unverified, that GitHub Advisory DB (and therefore Dependabot and dependency review) omits RustSec "unmaintained" informational advisories. OSV.dev is believed to ingest all RustSec advisories, including informational ones, so OSV-Scanner may show them, unlabelled, as "vulnerabilities". Check before claiming this as a differentiator.
- No platform found shows crates.io owner diffs (e.g. a crate gaining a new owner between the base and head lockfile). That looks like the clearest unique signal for the proposed tool, alongside yanked-version detection in PR comments.

### Gaps
- Whether GitHub Advisory DB imports RustSec informational advisories, and how OSV-Scanner labels them, was not verified from primary sources.
- Whether any platform flags yanked crate versions in PRs was not verified. No evidence of this was found.
