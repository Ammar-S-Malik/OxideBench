# Supply-chain security incidents and responses in the crates.io / Rust ecosystem (2022–2026)

Research date: 2026-12-14. Every item is dated. Unverified items are listed under Gaps.

## Q1: Malicious crates, typosquats, account takeovers and compromised crates on crates.io, 2022–2026

### Takeaway
crates.io has had a steady stream of small typosquat and impersonation campaigns since 2022. Most targeted crypto or wallet keys, credentials, `.env` files and CI secrets. Most had few or no real downstream users and were removed within hours to days. That changed on 2026-08-20, when a compromised maintainer pushed malicious versions of `arrayref` (about 152M downloads on the prior release), `internment` and `append-only-vec`. Each one pulled in a typosquat (`proc-macro1`) that ran its payload from `build.rs` at build time. This was the first high-impact account-compromise incident on crates.io. Detection almost always comes from outside the registry: Socket, Phylum/Veracode, Nextron Systems, or individual users. crates.io has not been the detector.

### Cited Findings

**Timeline**

- **2022-05-02 / 2022-05-10: `rustdecimal`, "CrateDepression".**
  - The crate typosquatted `rust_decimal`. It was identical except for a malicious `Decimal::new` function. Malicious versions ran from 1.22.0 to 1.23.5, it had fewer than 500 downloads, and no crates depended on it — [Rust blog advisory](https://blog.rust-lang.org/2022/05/10/malicious-crate-rustdecimal/)
  - It was reported by GitHub user safinaskar (Askar Safin) on 2022-05-03. The Rust Security Response WG was notified 2022-05-02 and published the advisory 2022-05-10 — [Rust blog](https://blog.rust-lang.org/2022/05/10/malicious-crate-rustdecimal/); [The Hacker News](https://thehackernews.com/2022/05/researchers-uncover-rust-supply-chain.html)
  - The payload targeted GitLab CI environments and fetched a Go second stage. Users were told to check for dependencies back to 2022-03-25 and to treat CI as compromised if any were found. Tracked as RUSTSEC-2022-0042, GHSA-7pwq-f4pq-78gm and MAL-2022-1 — [SentinelOne](https://www.sentinelone.com/labs/cratedepression-rust-supply-chain-attack-infects-cloud-ci-pipelines-with-go-malware/); [RustSec](https://rustsec.org/advisories/RUSTSEC-2022-0042)
- **2023-08-14 to 2023-08-18: nine typosquats by user "amaperf".**
  - Phylum's automated system flagged them on 2023-08-14 and reported them to the Rust Foundation and crates.io on 2023-08-16. The crates were yanked and the account locked immediately, then deleted from static.crates.io on 2023-08-18 at 17:22 UTC — [crates.io postmortem](https://blog.rust-lang.org/inside-rust/2023/09/01/crates-io-malware-postmortem/); [Veracode/Phylum](https://www.veracode.com/blog/rust-malware-staged-on-crates-io/)
  - Their `build.rs` sent the OS, IP and geolocation to a Telegram channel, and one version launched a bundled PuTTY. There was no evidence of real users; downloads came only from scanners and mirrors — [postmortem](https://blog.rust-lang.org/inside-rust/2023/09/01/crates-io-malware-postmortem/)
- **2024-04-05 / 2024-04-09: xz backdoor files shipped in a legitimate crate (`liblzma-sys` 0.3.2).**
  - This was not a malicious actor. The legitimate bindings crate vendored XZ Utils source that included the backdoor test files. Phylum flagged it within minutes of publishing and reported it 2024-04-09. The files were removed and affected versions of `liblzma` and `liblzma-sys` were yanked. Downloads before the yank were over 5,500 (`liblzma`) and over 1,100 (`liblzma-sys`) — [Veracode/Phylum](https://www.veracode.com/blog/rust-crate-shipping-xz-backdoor/)
- **2025-05-25 published / 2025-09-24 removed: `faster_log` and `async_println`.**
  - Both impersonated `fast_log` while keeping its real logging code. They scanned source files for Ethereum and Solana private keys and exfiltrated them at runtime. Downloads were 7,181 (`faster_log`) and 1,243 (`async_println`), and neither had downstream dependents — [Rust blog](https://blog.rust-lang.org/2025/09/24/crates.io-malicious-crates-fasterlog-and-asyncprintln); [Socket](https://socket.dev/blog/two-malicious-rust-crates-impersonate-popular-logger-to-steal-wallet-keys)
  - Detected by Socket's Threat Research Team. crates.io deleted the crates, locked the accounts and kept the files for analysis — [Rust blog](https://blog.rust-lang.org/2025/09/24/crates.io-malicious-crates-fasterlog-and-asyncprintln)
- **Mid-April 2025 published / 2025-12-02 deleted: `evm-units` and `uniswap-utils` (user "ablerust").**
  - `evm-units` posed as an EVM helper. It downloaded and silently ran OS-specific payloads aimed at crypto theft. `uniswap-utils` depended on it. Deleted at 22:01 UTC on 2025-12-02 and blogged 2025-12-03. Detected by Socket — [Rust blog](https://blog.rust-lang.org/2025/12/03/crates.io-malicious-crates-evm-units-and-uniswap-utils); [Socket](https://socket.dev/blog/malicious-rust-crate-evm-units-serves-cross-platform-payloads)
  - About 7,257 downloads of `evm-units` (13 versions) and about 7,441 of `uniswap-utils` (14 versions). RUSTSEC-2025-0147 was issued 2026-02-06 — [Socket via search summary](https://socket.dev/blog/malicious-rust-crate-evm-units-serves-cross-platform-payloads); [RustSec](https://rustsec.org/advisories/RUSTSEC-2025-0147)
- **2025-12-05: `finch-rust` and `sha-rust`.**
  - They impersonated the `finch` crate and pulled in a malicious dependency that exfiltrated data. Detected by Socket — [Rust blog](https://blog.rust-lang.org/2025/12/05/crates.io-malicious-crates-finch-rust-and-sha-rust); [Socket](https://socket.dev/blog/malicious-crate-mimicking-finch-exfiltrates-credentials)
- **2025-12-09: `finch_cli_rust`, `finch-rst` and `sha-rst` (follow-on).**
  - These stole credentials by impersonating `finch` and `finch_cli`. Reported by Matthias Zepper of National Genomics Infrastructure Sweden. Tracked as RUSTSEC-2025-0150/0151/0152 — [Rust blog 2026-02-13](https://blog.rust-lang.org/2026/02/13/crates.io-malicious-crate-update)
- **2026-02-06 and 2026-02-13: `polymarket-clients-sdk` and `polymarket-client-sdks`.**
  - Both typosquatted `polymarket-client-sdk` to steal credentials. The first was detected by Socket; the reporter of the second is unnamed. Tracked as RUSTSEC-2026-0010 and RUSTSEC-2026-0011 — [Rust blog](https://blog.rust-lang.org/2026/02/13/crates.io-malicious-crate-update)
- **Late Feb to early Mar 2026, reported 2026-03-11: five fake time utilities.**
  - The crates were `chrono_anchor`, `dnp3times`, `time_calibrator`, `time_calibrators` and `time-sync`. They impersonated timeapi.io and exfiltrated `.env` secrets to the lookalike domain `timeapis[.]io`. `chrono_anchor` was obfuscated and exfiltrated on every CI run. Detected by Socket (Kirill Boychenko) and removed; download counts were not reported — [The Hacker News](https://thehackernews.com/2026/03/five-malicious-rust-crates-and-ai-bot.html)
- **2026-08-20: maintainer compromise of `arrayref`, `internment` and `append-only-vec`. This is the major incident.**
  - Malicious versions were `arrayref@0.3.10`, `internment@0.8.7` and `append-only-vec@0.1.9`. Each added a dependency on the typosquat `proc-macro1` (mimicking `proc-macro2`). Its build script downloaded a payload. Related attacker crates were `proc-macro-en`, `aovine`, `arone`, `aronenao` and `tinymember` — [Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)
  - Timeline (UTC): reported at 07:15. The malicious versions were deleted at 08:41, 09:04 and 09:25, after roughly 86, 90 and 107 minutes online. The attacker had also yanked legitimate `arrayref` releases to push resolution toward the bad version; these were un-yanked. The account was locked. The vector was not disclosed beyond "computer or credentials are likely compromised" — [Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)
  - Detection credit: the Nextron Systems research team, per the Rust blog. Socket says its AI scanner flagged `proc-macro1` before the other two releases — [Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/); [Socket](https://www.socket.dev/blog/popular-rust-crates-compromised)
  - Payload: a cross-platform backdoor with persistence (HKCU Run key, systemd user service, or LaunchAgent). It inventoried Chromium login origins and extensions, used ten date-based fallback C2 domains, and ran at build time. RustSec noted roughly 152M downloads for the prior clean `arrayref` release. The Hacker News cites about 245M all-time downloads — [Socket](https://www.socket.dev/blog/popular-rust-crates-compromised); [The Hacker News](https://thehackernews.com/2026/08/rust-supply-chain-attack-puts-build.html)
  - Attribution conflict: the Cloud Security Alliance notes "DPRK infrastructure" overlap, while Socket makes no attribution. CSA cites CVE-2026-77651, but earlier reporting said no CVE had been assigned, so treat the CVE as unconfirmed — [CSA](https://labs.cloudsecurityalliance.org/research/csa-research-note-arrayref-rust-supply-chain-dprk-overlap-20/); [Socket](https://www.socket.dev/blog/popular-rust-crates-compromised)
  - BleepingComputer's headline calls the payload "infostealer malware". Socket says the analyzed stage does not decrypt stored passwords — [BleepingComputer](https://www.bleepingcomputer.com/news/security/hackers-poison-arrayref-rust-crate-to-push-infostealer-malware/amp/); [Socket](https://www.socket.dev/blog/popular-rust-crates-compromised)

### Inferences
- Attack patterns, in rough order of frequency:
  - Typosquats or impersonators of popular or niche crates, especially crypto/Web3 crates.
  - Hidden malicious dependencies, where a benign-looking crate depends on the payload crate (`uniswap-utils`, `finch-rust`, and `arrayref` via `proc-macro1`).
  - Build-time execution through `build.rs`.
- This matters directly for a Cargo.lock-diff tool. A check that flags **new crates entering the lockfile**, **new versions of existing crates that add new transitive dependencies**, very new or low-download crates, and **name similarity to popular crates** would have surfaced the 2026 `arrayref` attack: the delta was `proc-macro1`, a brand-new crate a few minutes old.
- Malicious versions stay live for minutes to hours. That is too short for advisory-database lag to help in real time, but long enough for CI to resolve them on `cargo update`. A PR-time check that sees a new, very fresh crate in the delta adds value even without an advisory.
- The 2026-08-20 attacker also yanked legitimate versions. A tool that reports "yanked versions" should not assume a yank is always benign or protective.

### Gaps
- No cumulative official count of malicious crates removed from crates.io. The February 2026 policy post gives none.
- The `arrayref` compromise vector (stolen token, phished account, or malware on the workstation) has not been publicly disclosed. CVE status is conflicting.
- Download counts for the March 2026 time-utility crates were not reported.
- I did not search for 2026 incidents after August (September to December 2026). Under the new February 2026 policy, low-impact cases appear only as RustSec advisories, not blog posts. Scanning rustsec.org for 2026 "malicious" advisories would close this gap.

## Q2: Notable non-malicious risk events (unmaintained-crate advisories, ownership transfers)

### Takeaway
RustSec "unmaintained" advisories against widely used crates (`yaml-rust`, `proc-macro-error`, `atty`, `paste`) have caused broad `cargo audit` and `cargo deny` noise and churn across the ecosystem. By mid-2026, crates.io showed these flags directly on crate pages. Ownership transfer of abandoned crates is still left to owners. The crates.io team proposed (RFC 3646, 2024) to stop mediating transfers, and long-running forum debates cite takeover-trust concerns.

### Cited Findings
- **RUSTSEC-2024-0320 (published 2024-03-20):** `yaml-rust` flagged unmaintained because the maintainer was unreachable. The advisory recommends the `yaml-rust2` fork — [OSV](https://osv.dev/vulnerability/RUSTSEC-2024-0320)
- **RUSTSEC-2024-0370 (published 2024-09-01):** `proc-macro-error` flagged unmaintained, with no commits for 2 years and no release for 4 years — [OSV](https://osv.dev/vulnerability/RUSTSEC-2024-0370)
- **RUSTSEC-2026-0173 (2026):** the `proc-macro-error2` fork is also now unmaintained. This shows that "migrate to the fork" advice can itself go stale. The issue date was not in the snippet — [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0173)
- **RUSTSEC-2024-0375 (2024-09-26):** `atty` flagged unmaintained. The separate RUSTSEC-2021-0145 covers unsoundness in it — [rustsec.org atty](https://rustsec.org/packages/atty.html)
- **RUSTSEC-2024-0436:** `paste` flagged unmaintained (informational, no patched versions) — [RustSec](https://rustsec.org/advisories/RUSTSEC-2024-0436)
- **Ownership transfer policy:** crates.io advises contacting the current owner directly to take over a crate. RFC 3646 (2024) proposed removing crates.io-team mediation of crate transfers because support requests about abandoned crates keep rising — [RFC 3646](https://rust-lang.github.io/rfcs/3646-remove-crate-transfer-mediation-policy.html); [crates.io policies](https://www.crates.io/policies)
- **Community concern:** forum participants have long flagged that a sudden ownership change of a depended-on crate creates trust issues. A 2019 pre-RFC for expropriating abandoned crates drew objections over the risk of malicious takeover — [internals: Abandoned crates](https://internals.rust-lang.org/t/abandoned-crates/3818/5); [Pre-RFC expropriation](https://internals.rust-lang.org/t/pre-rfc-crates-expropriation-policy/8668)

### Inferences
- These are high-fan-in crates, many pulled in transitively by `clap`, `serde_yaml`-era stacks and many proc-macro crates. A single unmaintained advisory can therefore light up a large share of Rust projects. A PR comment that shows only the *delta* (newly introduced unmaintained crates) rather than the full backlog avoids alert fatigue, which is a real differentiator over plain `cargo audit`.
- Owner and publisher changes are a meaningful signal. The `arrayref` case was a same-owner compromise, but ownership churn on abandoned crates is a recognized trust risk with no platform-level alerting to downstream users.

### Gaps
- `instant` unmaintained advisory: none was returned in my searches. I believe it is RUSTSEC-2024-0384 (late 2024), but this is unverified.
- `paste` advisory issue date not confirmed (likely early 2025).
- I found no specific, well-documented "crate ownership transfer controversy" incident on crates.io from 2022–2026 in my searches. Only policy-level debate turned up.

## Q3: What crates.io, the Rust Project and the Rust Foundation have shipped or announced (status as of Dec 2026)

### Takeaway
crates.io has shipped strong *publisher-side* controls:
- Trusted Publishing (OIDC) for GitHub Actions in July 2025, later extended to GitLab
- A Trusted-Publishing-only enforcement mode
- Removal of the risky `pull_request_target` and `workflow_run` triggers
- A RustSec Security tab and unmaintained warning banners on crate pages
- A source code viewer

The *consumer-side* and detection features are thinner. Upload malware and typosquat scanning has been "planned" since 2023 via Foundation prototypes (Typomania, Painter), and I found no evidence it is deployed as a gate. The version diff viewer is still "in the works". I found no sources on Sigstore signing or on alerts to dependents when ownership changes.

### Cited Findings
- **2023-09-01:** after the August 2023 incident, the Rust Foundation Security Initiative planned to scan all uploads for typosquatting and malicious file contents. Its prototypes "would have detected" the crates, and crates.io intends to implement them once ready — [postmortem](https://blog.rust-lang.org/inside-rust/2023/09/01/crates-io-malware-postmortem/)
- **Foundation tools:** Typomania is a reusable typosquat-detection library, and Painter builds an ecosystem-wide call graph. Both are reported as adopted by maintainers and researchers. I found no confirmation that upload scanning has shipped as a blocking gate — [Rust Foundation Security Initiative](https://rustfoundation.org/security-initiative/); [Security Initiative report Feb 2024](https://rustfoundation.org/resource/security-initiative-report-february-2024)
- **2025-07-11: Trusted Publishing launched** (RFC 3691, modeled on PyPI). It replaces long-lived API tokens with short-lived OIDC tokens from GitHub Actions, and the first release must be published manually — [Rust blog](https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07). The Rust Foundation 2025 technology report calls it "fully launched" — [Foundation report PDF](https://rustfoundation.org/wp-content/uploads/2025/08/technology-report-2025.pdf)
- **2026-01-21 crates.io development update** — [Rust blog](https://blog.rust-lang.org/2026/01/21/crates-io-development-update); [Socket summary 2026-01-27](https://socket.dev/blog/crates-security-tab-tightened-publishing-controls); [Help Net Security](https://www.helpnetsecurity.com/2026/01/21/rust-crates-io-security-update/). It included:
  - A **Security tab** showing RustSec advisories per version
  - Trusted Publishing for **GitLab CI/CD**
  - A **Trusted-Publishing-only mode**, so owners can disable token publishing
  - **Removal of the `pull_request_target` and `workflow_run` triggers** from Trusted Publishing
  - **Publication timestamps in the index**
  - Download counts limited to Cargo requests
  - GitHub OAuth tokens encrypted at rest
  - SLOC metrics on crate pages
- **2026-02-13 notification policy change:** crates.io no longer blogs every malicious crate. Every malware removal gets a RustSec advisory, and blog posts are reserved for crates with real usage. Standard response is to delete the crates, disable the accounts, and report to upstream providers — [Rust blog](https://blog.rust-lang.org/2026/02/13/crates.io-malicious-crate-update)
- **2026-07-13 crates.io development update** — [Rust blog](https://blog.rust-lang.org/2026/07/13/crates-io-development-update):
  - **Shipped:** a source code viewer showing the exact files `cargo` downloads, and **unmaintained-crate warning banners** linking to RustSec advisories.
  - **Planned:** a version-to-version diff viewer, and sign-in with identity providers other than GitHub.
  - **In progress:** usernames independent of GitHub (RFC 3946, accepted end of May 2026). Username changes are not yet available.
  - The update makes **no mention** of ownership-change notifications, typosquat checks, malware scanning, 2FA or signing.
- **2026-08-20 `arrayref` response:** deletion took about 1.5 hours after the report, the maliciously yanked versions were un-yanked, and the account was locked. No new publishing safeguards were announced in that post — [Rust blog](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)

### Inferences
- crates.io now shows "unmaintained" and "advisory" status per crate, but only on the website. Nothing surfaces it in the *PR workflow* as a *delta*. That is the gap the proposed tool fills.
- The planned diff viewer and the index publication timestamps are useful building blocks. Index timestamps make a "crate or version published less than N days ago" heuristic cheap to compute from the index. A tool could also link to the crates.io source viewer for new versions.
- Trusted Publishing reduces token theft but does not stop a compromised workstation or session from publishing, unless the owner has opted into TP-only mode. Whether a crate enforces TP-only could be a future risk signal, if that state is exposed through the API (unverified).

### Gaps
- **Sigstore / artifact signing for crates:** no 2022–2026 source found in this research. As far as I know it is still at RFC or discussion stage (unverified).
- **Ownership-change notifications:** I found no source showing crates.io notifies *dependents* of owner changes. Whether owners receive email on owner add or remove was not verified.
- **Typosquat and malware scanning in production:** status was not confirmed as of December 2026.
- **Cargo features:** `cargo info` (reportedly stabilized in Rust 1.82, October 2024) and `cargo report future-incompatibilities` were not sourced in this pass. No security-specific `cargo` feature (for example built-in audit) was confirmed.
- **Foundation AI work:** the Rust Foundation "AI Security Engineer in Residence" post (rustfoundation.org/?p=102547) turned up but was not read.

## Q4: How Rust incidents compare in frequency to npm and PyPI

### Takeaway
Rust is a tiny share of open-source malware. The major vendor reports (Sonatype, ReversingLabs) do not even break out crates.io in their headline figures, while npm accounts for roughly 90% of detected malicious packages. Publicly documented crates.io malware is on the order of a dozen or two named crates per year, against hundreds of thousands per year on npm. Severity per incident is rising in Rust, though, from zero-dependent typosquats in 2022–2025 to a build-time compromise of a crate with about 150M downloads in 2026.

### Cited Findings
- **Sonatype 2026 State of the Software Supply Chain:** 454,648 new malicious packages in 2025 across npm, PyPI, Maven Central, NuGet and Hugging Face, with about 1.233M cumulative. crates.io is not in the ecosystems listed — [Infosecurity Magazine](https://www.infosecurity-magazine.com/news/454000-malicious-open-source/); [Sonatype SSCR 2026](https://sonatype.com/state-of-the-software-supply-chain/2026/open-source-malware)
- **Sonatype quarterly malware index:** Q1 2026 logged 21,764 malicious packages (1,346,867 cumulative since 2017). Q3 2026 logged 149,329 (1,960,846 cumulative), with npm at 89.5% of the quarter — [Sonatype Q1 2026](https://www.sonatype.com/press-releases/sonatype-q1-2026-open-source-malware-index); [Sonatype Q3 2026](https://www.sonatype.com/q3-2026-malware-index)
- **ReversingLabs 2026 SSCS report (2026-01-27):** malicious open-source package detections rose 73% in 2025. npm was about 90% of open-source malware activity, and Shai-Hulud compromised over 1,000 npm packages. Malware discoveries on PyPI and NuGet declined. crates.io was not mentioned in coverage of the report — [ReversingLabs press release](https://www.reversinglabs.com/press-releases/reversinglabs-2026-software-supply-chain-security-report-identifies-73-increase-in-malicious-open-source-packages); [RL takeaways](https://reversinglabs.com/blog/sscs-report-2026-takeaways); [Security Boulevard](https://securityboulevard.com/2026/01/report-open-source-malware-instances-increased-73-in-2025/)
- **Official Rust count:** the crates.io team says most malicious crates it has handled showed "no evidence of real-world usage", which is the reason for the February 2026 policy change — [Rust blog](https://blog.rust-lang.org/2026/02/13/crates.io-malicious-crate-update)

### Inferences
- Counting named crates in the timeline above: about 1 in 2022, 9 in 2023, 0 malicious in 2024 (plus the xz-file incident), about 9 in 2025, and at least 14 in 2026 (2 Polymarket, 5 time utilities, 3 compromised plus 6 attacker crates). That is a rising trend from a very low base. These are only the publicly reported cases; the true number is likely higher, and RustSec advisories would give a fuller count.
- The threat is "real but low-volume". For a product pitch, the stronger arguments are (a) high-impact but rare compromises like `arrayref`, where build.rs gives instant code execution in CI, and (b) the everyday hygiene risks: unmaintained crates, yanks and staleness. Malware volume is not the strongest argument.

### Gaps
- No vendor report found that gives a crates.io-specific malicious-package count or per-ecosystem rate normalized by package count. The full Sonatype and ReversingLabs PDFs are gated and were not read.
- No Phylum, Veracode or Socket annual statistics specific to Rust were found.
