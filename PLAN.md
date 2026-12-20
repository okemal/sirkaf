# PLAN.md — Sirkaf (Alpha) Agentic Execution Plan

> **Schedule Model:** Dependency-ordered, gate-driven phases (schedule-independent). Assign calendar dates externally without altering phase entry/exit invariants.
> **Execution Mode:** Model-agnostic, PR-gated engineering workflow (supports single-model sequential sessions, multi-agent setups, or manual contributors), governed by the safety invariants and stop gates in `AGENTS.md`.
> **Team Scaling:** Phases 1–6 are designed to be **100% solo-deliverable** (~3.5k–4.5k LOC total Alpha hand-written code) by 1 lead engineer executing workstreams sequentially, while scaling cleanly to **2–3 engineers** across decoupled crate boundaries. **Phase 7 is deliberately not solo-deliverable:** community co-design, clinical/legal review, and native-speaker translation review require people outside engineering, and a project that cannot be reviewed by the community it serves cannot credibly claim to be safe for it.

---

## 1. Engineering Workflow Pattern

Each phase follows the same four-step, PR-gated cadence across three decoupled, crate-isolated workstreams (**Workstream A:** KB Supply Chain, Cryptography & Multilingual FTS5; **Workstream B:** First-Principles Pharmacology/Safety Engine & Guarded RAG; **Workstream C:** Native Android Shell, UniFFI & Legacy/Privacy QA). Shared root manifests (`Cargo.toml`, `rust-toolchain.toml`, `deny.toml`) and cross-crate schema/trait contracts merge first before parallel crate branches or worktree subagents fan out:

1. **Plan & Design:** Read relevant crates/specs read-only, produce Mathematical & Primary-Literature Provenance Dossiers for any clinical/PK logic, surface open edge cases, and lock file-level work slices with concrete pass/fail commands.
2. **Implement:** Execute each scoped slice on a dedicated feature branch (sequentially or in parallel via isolated worktrees where independent), running closed-loop verification commands after each meaningful change.
3. **Verify, PR & Audit:** Audit completed diffs against phase exit gates and `AGENTS.md` stop gates, then open a GitHub Pull Request against `main` for human review and approval. If an issue stalls after 2–3 debugging attempts, pause and surface a minimal reproducer for human intervention.
4. **Reflect:** Distill any newly discovered build, NDK, FTS5, numerical, or Android quirks into `AGENTS.md` Section 5 before starting the next phase.

**Mandatory Step 0 — Community & Expert Review (Phase 7 onward):** Any work that changes knowledge-base content, safety copy, crisis information, or user-facing behaviour must record **who from the affected community reviewed it, and what changed as a result**, before it merges. Minimum roles: lived-experience advisors in the target languages/regions, a clinician reviewer for clinical and harm-reduction content, a legal reviewer for statutory content, and native-speaker translators. Review artifacts are de-identified by default (`docs/community/`), participants may withdraw at any time, and findings are published as a decision log — **including decisions to reject a suggestion, and why**.

> **Honest status:** Phases 1–5 shipped with **no Step 0 evidence**. All 16 KB entries were authored and marked `last_verified` by the maintainer inside a single four-day window (2026-12-16 → 2026-12-20), with no documented independent clinical, legal, or native-speaker review. The Ed25519 pipeline proves **authenticity, not accuracy**. Phase 7 Slice 7A exists to correct this; until it completes, no part of Sirkaf may be described as community-reviewed or community-validated.

---

## 2. Locked Pre-Phase-1 Architecture Decisions

| Decision | Locked Alpha Choice |
| :--- | :--- |
| **Project & Crate Naming** | **Sirkaf** (*Lubunca*: "home / safe shelter"); crates `sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-ffi`, `sirkaf-kb-cli`; Android ID `org.sirkaf.app`. |
| **Code & Content Licensing** | Code: **GNU GPLv3 (`GPL-3.0`)** (reserving `MIT OR Apache-2.0` on core crates only if needed for future Beta iOS App Store distribution). Content: per-document YAML `license` (`CC-BY-SA-4.0` default for original `cited_summary`; upstream open/public-domain for `verbatim_open`). |
| **Initial Seed Jurisdictions & Languages** | Jurisdictions: `GLOBAL` (clinical/PK/harm-reduction) and `TR` (*TMK Madde 40* + 2018 AYM ruling). Languages (BCP-47): **`en` (English), `tr` (Turkish), `kmr` (Northern Kurdish / Kurmanji, plus `ckb` Sorani script folding), and `ar` (Arabic RTL)**. |
| **Harm-Reduction & Calculator Scope** | Deterministic SI lab converter, analytical 3-compartment PK curve simulator, and vial/syringe-volume/dead-space/MW calculator (all requiring primary-literature provenance + human sign-off), plus vetted harm-reduction guides (`tier_3_harm_reduction`). Strictly zero personalized dosing and zero vendor/sourcing links. |
| **Android UI Toolkit** | Classic Android XML Views + R8 shrinking (zero Compose/AndroidX runtime overhead, `~3.1 MB` offline split APK, zero-animation tabbed navigation) to preserve legacy 2–3 GB RAM performance and minimal APK footprint. |

### 2.1 Post-Alpha Amendments (Phase 7)

These amend the pre-Phase-1 table above. Each is a **safety or correctness decision**, not a feature decision, and each requires explicit human approval before implementation.

| Decision | Locked Phase 7 Choice | Rationale & Gate |
| :--- | :--- | :--- |
| **Community Co-Design Prerequisite** | No further content, safety-copy, crisis-information, or UX-affecting change ships without documented input from lived-experience advisors. A needs assessment precedes all content expansion. | Phases 1–5 shipped with zero documented co-design; the implicit user ("can sideload an APK and verify `SHA256SUMS.txt`") is an untested assumption. Slice 7A. |
| **Content Review Model** | Every KB entry carries a `review_status` (`maintainer_only` \| `community_reviewed` \| `clinician_reviewed` \| `legal_reviewed`), a reviewer **role** (never a name without consent), and a review date. Statutory entries require a legal reviewer before any public release; translations require native-speaker review with back-translation. | Makes "who checked this, and how" visible to users instead of implied by a signature. Schema change → `schema_version` bump → FFI change → **Stop Gate #3**. |
| **Correction & Revocation Channel** | A signed **advisory manifest**, independent of `pack_version`, carrying `withdrawn` / `corrected` / `caution` records (`doc_id`, severity, message, `issued_utc`, optional replacement). Monotonic `advisory_version`. Verified against the **existing** pinned key — no new key. When no advisory has been imported, the app states plainly that retractions may be missing. | Anti-rollback prevents downgrade but provides **no way to retract**. A wrong legal or clinical entry would otherwise keep rendering forever to offline users. **Stop Gate #2** (key reuse) + **#3** (FFI). |
| **AI Scope Constraint** | AI stays disabled by default and compiled out of `offline`. If ever enabled, it is restricted to **plain-language rewriting of a passage already shown verbatim**, and **never** summarizes statutory/legal entries. The `(value, unit)` verifier's inability to detect a wrong paraphrase is documented in-app. | The verifier is numeric; legal and clinical errors are prose. Slice 6C deferred pending 7A. |
| **Distribution Beyond the App** | Static zero-JS HTML and printable zine exports are permitted **only** if each artifact states its trust properties honestly (a copied file is not signature-verified unless it actually implements verification) and ships a user-checkable integrity recipe. | Reaches people who cannot — or must not — install an app, without diluting the verified path's credibility. Slice 7F. |
| **Crisis & Safety Directory** | Jurisdiction-keyed, offline, with explicit safety caveats (including whether contacting emergency services may involve police) and an honest "no verified safe option known" state. **No guessed numbers, ever.** | A wrong emergency number or an unsafe referral is worse than a generic instruction. Slice 7D. |
| **Key Stewardship & Succession** | Publish the verifying key out-of-band across independent channels; document a handover and rotation path; evaluate a **separate revocation key** so a steward can retract content without the pack-signing seed. | Bus factor is currently 1: one pinned key, one CODEOWNER. If the maintainer becomes unavailable, content can no longer be corrected. **Stop Gate #2**. |
| **Feedback Without Telemetry** | An in-app "report a problem with this entry" action that composes a pre-filled issue/email locally, with zero analytics and zero automatic network calls. | Telemetry is banned by design, so an explicit user-initiated channel is the only honest feedback loop. |

---

## 3. Schedule-Independent Phased Roadmap

### Phase 1 — Foundation, Workspace & Threat Model *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Bootstrap and verify local/CI toolchain: commit `rust-toolchain.toml` pinning stable Rust + `aarch64-linux-android` + `armv7-linux-androideabi` + `clippy` + `rustfmt`; install and verify Android NDK (r28+), `cargo-deny`, `cargo-audit`, and `cargo-ndk`.
- **Work Slices:**
  - **Slice 1A (Workstream A):** Define YAML 1.2 frontmatter schema (`doc_id`, `jurisdiction`, `language`, `evidence_tier`, `content_mode`, `license`, `source_citation`, `source_url`, `last_verified`, `review_cycle_days`) and SQLite + FTS5 normalized shadow-column schema in `sirkaf-kb`.
  - **Slice 1B (Workstream B):** Finalize clinical/regulatory & harm-reduction boundary doc (`docs/regulatory-boundary.md`), threat model (`docs/threat-model.md`, including `FLAG_SECURE`, IME privacy, cleartext ban, and TLS SNI disclosures), and `sirkaf-safety` pure-function signatures.
  - **Slice 1C (Workstream C):** Scaffold Cargo workspace (`sirkaf-safety`, `sirkaf-kb`, `sirkaf-core`, `sirkaf-ffi`, `sirkaf-kb-cli`), `deny.toml`, `./scripts/verify.sh`, GitHub Actions CI (`clippy -D warnings`, `cargo-deny`, `cargo-audit`), and verify `arm64-v8a` + `armeabi-v7a` NDK cross-compilation.
- **Objective Exit Gate:**
  - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo ndk -t arm64-v8a -t armeabi-v7a check -p sirkaf-ffi` pass cleanly.
  - `#![forbid(unsafe_code)]` verified on all pure-logic crates; zero hand-written `unsafe` in `sirkaf-ffi`.

---

### Phase 2 — Verified Core Safety/PK Engine & KB Supply Chain *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check (Mandatory Human Oversight Gate):**
  - Present and obtain explicit human approval on the **Mathematical & Primary-Literature Provenance Dossier** covering: (a) clinical lab SI conversion constants & ranges, (b) IUPAC/PubChem ester molecular weights & syringe volume/dead-space sanity bounds, and (c) analytical 3-compartment PK ODE confluent stability proofs, primary clinical study parameters (Oriowo 1980, Kuhl 2005, Recio/Garza-Flores 1986, Sierra-Ramírez 2011), and secondary cross-checks against MIT-licensed `estrannaise.js`.
  - Confirm CI blocks `verbatim_open` entries pointing to CC BY-NC-ND or all-rights-reserved sources (WPATH SoC 8, UCSF, *Transfeminine Science*) and blocks vendor/sourcing URLs.
- **Work Slices:**
  - **Slice 2A (Workstream A):** Build `sirkaf-kb-cli` deterministic SQLite+FTS5 compiler (`serde_norway` YAML 1.2 parsing, `BTreeMap` ordering, `page_size=4096`, `secure_delete=ON`, FTS5 `optimize`, `VACUUM`), SHA-256 digester, Ed25519 manifest signer with monotonic `pack_version` + `schema_version`, GitHub Actions license + numeric-diff CI alarm, and license-compliant multilingual seed dataset (`en`, `tr`, `kmr`, `ar`).
  - **Slice 2B (Workstream A):** Implement `sirkaf-kb` Ed25519 verification against pinned pubkey (with parameterized test-key constructors for CI/agent tamper tests while keeping production release keys air-gapped), monotonic `pack_version` anti-rollback enforcement, atomic filesystem swap, shared pure-Rust locale search normalization (`en`/`tr`/`kmr`/`ckb`/`ar`) over FTS5 `unicode61 remove_diacritics 2` shadow columns, literal `OR`-tokenized query sanitization, and composite BM25 + term-coverage gate.
  - **Slice 2C (Workstream B):** Implement `sirkaf-safety`: (1) SI unit conversions rejecting `NaN`/`±Inf`/negative inputs + extreme-value sanity prompts, (2) numerically stable 3-compartment PK evaluator (confluent divided-difference / $3\times 3$ matrix exponential + `expm1` closed-form steady state + variability quantiles), (3) concentration/syringe-volume/dead-space/MW calculator with 10x typo guards, (4) pre-LLM emergency red-flag rules, (5) explicit-date `today_utc` TTL + offline clock-skew fail-closed status, and (6) fail-closed `(value, unit)` + shared-unit range + locale decimal + standalone-number + citation verifier—all backed by `proptest` mass-conservation/round-trip suites and bounded fuzz targets (`-- -runs=50000`).
- **Objective Exit Gate:**
  - Two independent runs of `sirkaf-kb-cli` on the same commit produce byte-identical SHA-256 digests.
  - 100% tamper and downgrade/rollback rejection on unsigned, bit-flipped, older `pack_version`, or manifest-mismatched `.pack` files.
  - Workspace release `overflow-checks = true` active; zero crashes across `proptest` (including PK confluent-rate & mass-conservation properties) and bounded fuzz runs (`-- -runs=50000`).

---

### Phase 3 — Offline Android MVP (Zero-Network Client) *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Confirm Compose vs. XML Views decision from legacy-RAM prototype (`<= 60 MB` idle RAM ceiling).
  - Verify headless API 26/27 2 GB RAM AVD (`-tcpdump` host PCAP capture) for automated agent gates plus physical 2–3 GB RAM Android 8/9 hardware for human sign-off.
- **Work Slices:**
  - **Slice 3A (Workstream C):** Expose synchronous `sirkaf-core` offline search, lab/PK/volume calculators, and `.pack` import APIs through `sirkaf-ffi` (UniFFI Kotlin bindings via `jna:<ver>@aar` + R8 keep-rules, invoked on `Dispatchers.IO`, with 16 KB ELF alignment verified on `arm64-v8a`, compiled without `rag-https` Cargo feature).
  - **Slice 3B (Workstream C):** Build thin Kotlin UI (`minSdk 26`, omitting `android.permission.INTERNET` in Phase 3's offline MVP / `offline` flavor) with jurisdiction/language filters (`en`, `tr`, `kmr`, `ar` RTL), FTS5 search displaying `evidence_tier`, `source_citation`/`source_url`, and amber staleness/clock-skew banners, stateless in-memory lab/volume/PK-curve calculators, local `.pack` import, and a persistent one-tap Emergency & Crisis Resources button.
  - **Slice 3C (Workstream C):** Enforce Activity-wide `FLAG_SECURE`, `IME_FLAG_NO_PERSONALIZED_LEARNING`, and `network_security_config.xml` (`cleartextTrafficPermitted="false"`); run automated TalkBack (`uiautomator dump`) and debug-hook RTL (`ar`)/light/dark visual QA.
- **Objective Exit Gate:**
  - Split APKs `<= 15 MB` per ABI; seed `.pack <= 15 MB`; zero `INTERNET` permission in Phase 3 manifest.
  - **Automated Agent Gate:** Headless 2 GB RAM API 26/27 AVD `-tcpdump` PCAP audit records zero outbound packets, idle RAM `<= 60 MB`, and TalkBack/RTL/theme checks pass.
  - **Human Device Sign-Off:** P95 FTS5 latency `<= 50 ms` and idle RAM `<= 60 MB` confirmed on physical 2–3 GB RAM Android 8/9 hardware.

---

### Phase 4 — Opt-In Guarded RAG Pipeline *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Confirm AI remains disabled by default (and absent from the `offline` APK flavor) with zero network traffic until explicitly enabled in the `standard` flavor with a user-supplied OpenAI-compatible HTTPS URL.
  - Stand up deterministic local mock HTTP server for CI tests plus a team-managed stateless `llama-server` for live validation.
- **Work Slices:**
  - **Slice 4A (Workstream B):** Implement `<150`-LOC deterministic query router in `sirkaf-core` (red-flag short-circuit → staleness-filtered FTS5 → composite BM25 abstention gate → consent boundary).
  - **Slice 4B (Workstream B):** Build synchronous `ureq` + `rustls` (`ring`) strictly extractive client behind `rag-https` feature sending only non-expired FTS5 chunks with citation IDs (`https://`-only, `max_redirects(0)`, strict timeouts, `<= 64 KB` response cap).
  - **Slice 4C (Workstream B):** Harden fail-closed post-LLM `(value, unit)` + range/locale/standalone-number + citation verifier and build adversarial mock-LLM harness (injected ungrounded numbers, swapped units, missing citations, expired-doc queries).
  - **Slice 4D (Workstream C):** Add explicit network-boundary consent UI (warning about TLS SNI/IP visibility without OS-level VPN/Orbot) and side-by-side rendering showing the verbatim KB passage beside any non-authoritative AI summary.
- **Objective Exit Gate:**
  - 100% pre-LLM interception on the curated acute-emergency red-flag suite (zero network calls issued).
  - 100% fail-closed fallback to verbatim KB passages on injected ungrounded `(value, unit)` pairs, standalone numbers, or missing citations in mock LLM outputs.
  - Zero remote calls when composite BM25 confidence fails or matching records are expired/clock-skewed.

---

### Phase 5 — Security Audit, Adversarial QA & Alpha Release *(Completed — `v0.1.0-alpha.1`)*

- **Pre-Flight Check:**
  - Freeze feature additions; lock `Cargo.lock`, Android Gradle dependencies, and NDK/Rust versions for reproducible builds.
- **Verification & Audit Suites:**
  - **Adversarial Medical, PK & Emergency Harness:** Run 100+ curated clinical, emergency, PK-edge-case, 10x syringe-error, unit-swap, and abstention test cases across `en`/`tr`/`kmr`/`ar`; require 100% pass rate on hard safety gates.
  - **Cryptographic & Supply-Chain Audit:** Verify tamper and anti-rollback rejection, pinned Ed25519 key integrity, `cargo audit`, `cargo deny`, and per-document license + zero-vendor compliance across all seed entries.
  - **Privacy & Legacy Hardware Sign-Off:** Re-run automated headless AVD `-tcpdump` offline PCAP audit, `FLAG_SECURE`/IME/cleartext-ban checks, and TalkBack/RTL QA, followed by human sign-off benchmarks on physical 2–3 GB RAM Android 8/9 hardware.
  - **Reproducible Split APK Release:** Build deterministic signed `arm64-v8a` and `armeabi-v7a` APKs (`offline` and `standard` flavors) and publish to GitHub Releases with Obtainium/F-Droid metadata, accompanied by a pre-release architecture and trust-boundary walkthrough for human sign-off. *(Published as [`v0.1.0-alpha.1`](https://github.com/okemal/sirkaf/releases/tag/v0.1.0-alpha.1) with `SHA256SUMS.txt` and `docs/phase5-alpha-audit.md`.)*

---

### Phase 6 — Post-Alpha Polish, Clinical Expansion & Beta Readiness *(Active — remaining slices superseded in priority by Phase 7)*

> **Sequencing Amendment (safety-first re-prioritization):** Phase 7 takes priority over the remaining Phase 6 slices for any decision touching content, safety copy, or user-facing behaviour. In particular: **no new clinical or legal claims ship** until Slices 7B (retraction infrastructure) and 7C (expert review) land — corrections, retractions, and safety warnings to existing entries remain unconditionally permitted and take precedence over all other work. The physical legacy-hardware sign-off in Slice 6B continues in parallel because it is independent of content review.

- **Slice 6A (Android UX Navigation & Calculator/Chart Guidance — Completed via PR #13):**
  - Replace vertical single-column scrolling with a zero-animation pinned 3-tab header (`Search` | `Calculators` | `Pack`) and 3-button calculator sub-selector (`Lab SI` | `Volume` | `PK Curve`).
  - Replace the prominent full-width red bottom emergency banner with a calm, dignified, one-tap `Urgent help` outlined pill in the pinned header — keeping urgent support immediately reachable across every tab without stigmatizing or alarmist framing, while reclaiming vertical screen space.
  - Add a 1-tap `⇄ Swap units` action in Lab SI, a static `pg/mL` + `Median` + `Band` legend strip in `PkCurveView`, and collapsible non-prescriptive `How this works` explanations across all 4 locales (`en`, `tr`, `kmr`, `ar` RTL) with zero extra runtime dependencies or animations.
- **Slice 6B (Clinical Provenance, KB Growth & Legacy Hardware Sign-Off):**
  - Complete primary-literature provenance dossier and human sign-off for injectable **testosterone ester** 3-compartment PK fits (keeping SI/ester-MW/volume support active today while gating T PK curves behind provenance review). ✅ Delivered (PRs #19/#20).
  - Expand license-compliant multilingual KB packs and statutory jurisdiction coverage ✅ (DE/NL/GB + GLOBAL safety entries, PR #21), and record physical 2–3 GB RAM Android 8/9 hardware benchmark sign-off (`<= 50 ms` P95 FTS5 latency, `<= 60 MB` idle RAM). **Benchmark tooling delivered and validated** (`Benchmark.kt` debug hook + `scripts/benchmark-legacy-device.sh` + `docs/legacy-benchmark.md`); verified en route that emulated Android 8/9 is impossible on x86_64 hosts (no ARM translation in API 26–28 x86 images; `arm64-v8a` images refused by QEMU2; `armeabi-v7a` images end at API 25) — the legacy gates therefore await **physical hardware** (or an ARM-host emulator), with the harness already proven end-to-end on a modern AVD.
- **Slice 6C (Optional On-Device / Self-Hosted Extractive AI — Deferred Indefinitely):**
  - Evaluate an optional, separate high-memory tier or self-hosted `llama-server` / on-device `LiteRT-LM` (`MedGemma-2-e4b-it`) integration strictly for capable devices, gated behind the same fail-closed `sirkaf-safety` post-LLM verifier while keeping the default `offline` APK minimal (`<= 15 MB`) and zero-permission.
  - **Status: deferred indefinitely, pending Slice 7A.** Do not begin implementation before the needs assessment reports whether the target community wants AI summaries at all. If the assessment supports revisiting it, the constraints in §2.1 apply without exception: AI stays off by default, never summarizes statutory/legal entries, is limited to plain-language rewriting of a passage already shown verbatim, and the app documents that the `(value, unit)` verifier cannot detect a wrong paraphrase. Engineering effort should go to content depth (Slice 7E) first.
- **Slice 6D (Beta Distribution & iOS):**
  - Submit F-Droid build recipe, publish reproducible signed Beta releases, and build a thin SwiftUI iOS shell over the existing UniFFI `sirkaf-ffi` contract.
  - **Sequenced after Slice 7A**, because the needs assessment determines whether an iOS shell is even the right reach strategy: a static HTML export or printable zine (Slice 7F) may serve people who cannot install an app more effectively and at far lower cost. No public Beta announcement before Slices 7A–7C complete.

### Phase 7 — Community Co-Design, Content Safety Infrastructure & Reach *(Next — highest priority)*

> **Why this phase exists (honest retrospective):** Phases 1–5 produced a technically strong Alpha (`v0.1.0-alpha.1`) with **zero documented community co-design, zero independent clinical or legal review, and zero native-speaker translation review**. The engineering investment is real — deterministic PK math, Ed25519 pack integrity, a credible threat model — but none of it answers the question that matters most to a user: *is this information correct, and does it fit my life?* This phase closes that gap **before** further content expansion, any public Beta announcement, or any wider distribution.

- **Pre-Flight Check (Mandatory Human Oversight Gate):**
  - **Resourcing comes first.** Recruit and, where funding allows, **compensate** lived-experience advisors, a clinician reviewer, a legal reviewer, and native-speaker translators before content work proceeds. If that resourcing is unavailable, the correct decision is to **freeze content expansion and public promotion** — never to ship unreviewed material and call it reviewed. Record the decision in `docs/community/`.
  - Obtain explicit human approval (**Stop Gate #3**) for the schema and FFI changes in Slice 7B before any implementation.
  - Confirm **no new Ed25519 key** is introduced without separate approval (**Stop Gate #2**): retraction reuses the existing pinned verifying key, or an explicitly approved revocation key.
  - Content freeze in force until 7B and 7C land: no new clinical or legal claims. Corrections, retractions, and safety warnings are always allowed and always prioritized.

- **Slice 7A — Community Needs Assessment & Advisory Circle *(blocks 7C–7H, 6C, and 6D)*:**
  - Convene an advisory circle: at least one lived-experience advisor per target language/region (`en`, `tr`, `kmr`/`ckb`, `ar`), plus clinician, legal, and translation reviewers. Record **roles, not names**, unless a participant explicitly consents.
  - **Participant safety protocol (non-negotiable — interviewing trans people in hostile jurisdictions creates risk for *them*, not just for the project):** no recordings without explicit consent; no real names, locations, employers, or identifying details in the repository; encrypted channels of the participant's choosing; an anonymous contribution path; unconditional right to withdraw and have prior contributions removed; and **never ask an advisor to disclose medical history, legal status, immigration status, or anything else that could endanger them.** Compensation, where funded, must never be contingent on agreeing with the project.
  - **Assumption-testing interview guide** — the goal is to *falsify* current design assumptions, not to validate them:
    - Device reality: Android version and iOS share, whether sideloading an APK is realistic, whether an app icon and package name that signal the project's purpose is itself a risk.
    - Format: app vs. a file/web page vs. printed material; what people would actually use when they are scared or in a hurry.
    - Content priorities: which questions they actually have (access, cost, legal process, safety, mental health) versus what the app currently emphasizes (PK curves, SI conversion, syringe math).
    - Zero-PHI trade-off: is "nothing is ever saved" a benefit or a barrier? Would a stateless, user-held summary to show a clinician be wanted?
    - AI: is it wanted at all, and would it be trusted?
    - Crisis support: what is actually safe and useful where they live — including cases where emergency services are *not* safe to call.
    - What would make them stop using it, or put them at risk.
  - **Deliverables:** de-identified findings in `docs/community/needs-assessment-<date>.md`; a public decision log of what changed in `PLAN.md`, the UI, and the KB — including suggestions that were **rejected and why**; and a short plain-language report back to participants.
  - **Decisions explicitly delegated to the advisory circle (do not decide unilaterally):** whether the app should offer neutral/stealth iconography and under what trade-offs; whether any optional local export is acceptable under Zero-PHI; whether a provider or organization directory is safe to ship at all (targeting/doxxing risk); and how to handle youth-facing content, including whether to state an explicit scope limit.

- **Slice 7B — Correction, Revocation & Review-Status Infrastructure *(safety-critical; highest-priority engineering item)*:**
  - **Sequencing:** may proceed in parallel with Slice 7A — the retraction gap exists regardless of what the needs assessment finds — but all user-facing wording (warning text, badge labels, the "signed ≠ correct" statement) must be reviewed by the advisory circle before release.
  - Design and implement a signed **advisory manifest**, independent of `pack_version`: `advisory_version` (monotonic), `issued_utc`, and a list of records `{doc_id, kind: withdrawn|corrected|caution, severity, message, optional replacement_doc_id}`. Verified against the existing pinned Ed25519 key; rejected if unsigned, tampered, or older than the active advisory.
  - **Fail-closed UX:** a `withdrawn` entry suppresses its content and renders the reason and date instead. When **no** advisory has been imported, the app states plainly that retractions may be missing — an offline user must never be led to believe that absence of a warning means the content is current.
  - Add `review_status`, `reviewed_by_role`, `reviewed_utc`, and `review_notes` to the KB schema (`crates/sirkaf-kb/src/schema.rs`); bump `schema_version`; surface a per-entry badge and the next-review date; add a plain "signed ≠ correct" statement to the pack/about screen.
  - Extend the tamper suite and adversarial fixtures: unsigned/bit-flipped/rolled-back advisories, a withdrawn `doc_id` that must not render content, and a stale-pack-plus-fresh-advisory combination.
  - Update `AGENTS.md` §4.2 with a **Content Review Stop Gate** once the review model is approved, so future content changes cannot bypass it.
  - **Objective Exit Gate:** a signed advisory naming a shipped `doc_id` causes the app to suppress that content and show the reason; unsigned, tampered, and older advisories are rejected 100% of the time; the no-advisory state is visible; `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo deny check` pass.

- **Slice 7C — Expert & Native-Speaker Review of Shipped Content *(blocks all new content)*:**
  - Legal review of every statutory entry (`TR`, `DE`, `NL`, `GB`) and every legal translation. Legal claims are prose and **cannot** be validated by the numeric `(value, unit)` verifier — this is the project's highest-liability, lowest-verification surface.
  - Clinician review of every `tier_1_clinical` and `tier_3_harm_reduction` entry, including the harm-reduction claims about self-ordered bloodwork and injection practice.
  - Native-speaker review of all `tr`, `kmr`/`ckb`, and `ar` text with back-translation checking; any machine-drafted or unverified translation is labelled as such in `review_status` rather than silently shipped.
  - Corrections ship as advisory/pack updates and are recorded in a **public content-correction log** (what was wrong, when, and what replaced it).
  - **Objective Exit Gate:** 100% of shipped entries carry an accurate `review_status`; **zero** statutory entries remain `maintainer_only` at any public release; the correction log exists and is reachable from the app's about screen.

- **Slice 7D — Jurisdiction-Keyed Offline Crisis & Safety Directory:**
  - Replace the generic "call 112 / your local crisis line" dialog with per-jurisdiction entries: emergency number, crisis line, trans-specific support organization, plus an explicit **safety caveat** field (for example, whether contacting emergency services may involve police, or whether a service is known to be unsafe for trans people) and an honest "no verified safe option known" state.
  - **Never display a guessed number.** If a jurisdiction has not been verified by someone with local knowledge, show generic guidance instead.
  - **Objective Exit Gate:** every directory entry has a documented verification source and date; an adversarial test asserts that an unverified jurisdiction renders no number; the pre-LLM red-flag suite is extended to cover the directory.

- **Slice 7E — Content Depth *(gated on 7C)*:**
  - Candidate additions, each requiring review and (for any clinical constant) a **Stop Gate #1** provenance dossier: drug interactions and contraindications; missed or late dose guidance; injection-safety depth (gauge and length by site, excipient allergies, storage, beyond-use dates, multi-dose vial sterility); HIV/STI harm reduction (PrEP/PEP access, testing, hepatitis); care-navigation content (first appointment, questions to ask, document checklists); a plain-language layer for high-register prose; and a **separate** legal track for refugees and asylum seekers, whose route (international protection) differs entirely from citizen procedures and for whom a citizen-procedure summary could actively mislead.
  - Standing exclusions remain: no personalized dosing, no diagnostic interpretation, no vendor/sourcing content, and **no AI-drafted clinical or legal claims** (`CONTRIBUTING.md`).
  - **Objective Exit Gate:** every new entry carries `review_status`; all Stop Gate #1 dossiers are human-approved; the adversarial suite grows to cover each new topic.

- **Slice 7F — Reach Without Installation *(gated on 7A)*:**
  - A static, **zero-JS** HTML export of the pack and printable translated zine/PDF leaflets, shareable as a file over Signal/Telegram or on a USB stick — no install, no icon, no app footprint.
  - **Trust honesty is a hard requirement:** each artifact states what it does and does not guarantee (a copied file is not signature-verified unless it implements verification) and ships a user-checkable integrity recipe (for example, comparing the file's SHA-256 against a signed release manifest).
  - Zero external resources, zero CDN fonts, zero analytics; must work from `file://`.
  - **Objective Exit Gate:** a static audit shows zero network references in every artifact; the verification recipe is published and tested; no artifact claims cryptographic verification it does not perform.

- **Slice 7G — Key Stewardship, Succession & Feedback Channel:**
  - Publish the verifying key out-of-band across independent channels so users can detect a substituted key; document a **handover and rotation path** for the case where the maintainer becomes unavailable (Stop Gate #2).
  - Evaluate a **separate revocation key** so a trusted steward can retract content without holding the pack-signing seed — retraction authority should be easier to delegate than content authority.
  - Add the in-app "report a problem with this entry" action (pre-filled issue/email composed locally, zero automatic network calls), plus an offline-friendly alternative if the advisory circle asks for one.
  - **Objective Exit Gate:** a written succession plan exists; the retraction path is exercised in tests without the pack-signing seed; the feedback action is verified to make no network call unless the user explicitly sends.

- **Slice 7H — Pre-Beta Safety Review:**
  - Re-run the full acceptance scorecard, the adversarial suite, and both verification harnesses, and add a **community safety review** (advisors re-check the shipped build against the needs assessment) before any public Beta announcement.
  - **Objective Exit Gate:** all §4 and §4.1 gates pass or carry an explicitly accepted, documented residual risk signed off by a human.

- **Objective Exit Gate (Phase 7):**
  - Advisory circle convened with documented roles; de-identified needs assessment published; at least three documented roadmap/UX/content changes traceable to findings, or documented reasons for declining them.
  - 100% of shipped KB entries carry an accurate `review_status`; zero statutory entries remain `maintainer_only` in any public release.
  - Retraction proven end-to-end (content suppressed + reason shown; unsigned/tampered/rolled-back advisories rejected; "no advisories imported" state visible).
  - Crisis directory fully sourced, with no guessed numbers for unverified jurisdictions.
  - `./scripts/verify.sh` and `./scripts/verify-android.sh` pass with the tamper and adversarial suites extended for advisories, review-status rendering, and the crisis directory.

---

## 4. Master Alpha Acceptance Scorecard

| Gate | Quantitative Target | Primary Verifier | `v0.1.0-alpha.1` Status |
| :--- | :--- | :--- | :--- |
| **Split APK Footprint** | `<= 15 MB` per ABI (`arm64-v8a`, `armeabi-v7a`) | CI artifact-size check | **PASS** (`~3.1 MB` offline, `~3.8 MB` standard) |
| **Seed KB Pack Size** | `<= 15 MB` baseline `.pack` | CI artifact-size check | **PASS** (`~98 KB`) |
| **Legacy Search Latency** | P95 FTS5 latency `<= 50 ms` (2–3 GB RAM Android 8/9) | Instrumented device benchmark | **Pending physical Android 8/9 hardware sign-off** |
| **Legacy Idle Memory** | `<= 60 MB` idle RAM (2–3 GB RAM Android 8/9) | `dumpsys meminfo` profile | **Verified on API 36 device (`13.5 MB` native / `2.1 MB` Java heap); pending Android 8/9 sign-off** |
| **Cryptographic Integrity** | 100% rejection of unsigned/tampered/rolled-back packs & manifests | `sirkaf-kb` tamper suite | **PASS** |
| **Calculator Rigor & Oversight** | 100% pass on PK confluent/mass-conservation & 10x volume guard suites + signed provenance dossier | `sirkaf-safety` `proptest` + human sign-off | **PASS** (Estradiol presets & IUPAC 2021 approved in Phase 2; Testosterone presets approved & delivered in Slice 6B — dossier §4, PRs #19/#20) |
| **Emergency Interception** | 100% pre-LLM match on curated acute-emergency suite + persistent UI button | `sirkaf-safety` adversarial harness | **PASS** (125/125 adversarial cases) |
| **Post-LLM Fidelity** | 100% fail-closed blocking of injected ungrounded `(value, unit)` pairs & numbers | Mock LLM verifier harness | **PASS** (100% fail-closed) |
| **Offline Network Privacy** | 0 outbound packets in full offline workflow | PCAP capture audit + `aapt2` zero-permission gate | **PASS** (0 permissions in `offline` APK) |
| **Code Safety** | Zero `unsafe` in pure-logic crates; zero `clippy -D warnings` / `cargo audit` issues | Rust CI pipeline | **PASS** |

### 4.1 Phase 7 Safety & Community Gates *(Post-Alpha — not covered by the Alpha scorecard above)*

The Alpha scorecard measures whether the software is built correctly. These gates measure whether the content is **correct, reviewable, retractable, and wanted by the people it serves** — the failure modes the Alpha gates cannot detect.

| Gate | Quantitative Target | Primary Verifier | Status |
| :--- | :--- | :--- | :--- |
| **Community Co-Design** | Advisory circle convened (`>= 1` lived-experience advisor per target language + clinician + legal + translation reviewers); de-identified needs assessment published; `>= 3` documented plan/UX/content changes traceable to findings (or documented reasons for declining) | `docs/community/` decision log | **Not started (Slice 7A)** |
| **Content Review Coverage** | 100% of shipped entries carry an accurate `review_status`; **0** statutory entries `maintainer_only` at any public release | Schema + pack audit (`sirkaf-kb-cli`) | **Not started (Slices 7B/7C)** — all 16 entries are currently maintainer-authored |
| **Retraction Capability** | A signed advisory naming a shipped `doc_id` suppresses the content and shows the reason; 100% rejection of unsigned/tampered/rolled-back advisories; "no advisories imported" state always visible | Extended `sirkaf-kb` tamper suite + adversarial fixtures | **Not started (Slice 7B)** — **no revocation mechanism exists today** |
| **Legal Content Verification** | 100% of statutory entries and legal translations reviewed by a legal reviewer; public correction log maintained | Review records + correction log | **Not started (Slice 7C)** |
| **Translation Verification** | 100% of `tr`/`kmr`/`ckb`/`ar` entries native-speaker reviewed with back-translation; machine-drafted text labelled, not silently shipped | Review records | **Not started (Slice 7C)** |
| **Crisis Directory Accuracy** | 100% of directory entries have a verification source and date; **0** guessed numbers for unverified jurisdictions | Fixture audit + adversarial suite | **Not started (Slice 7D)** — current dialog is generic (`112`) |
| **AI Scope Containment** | AI off by default, absent from `offline`, never summarizes legal entries, limited to plain-language rewrite of a shown passage, verifier limits documented in-app | Code audit + adversarial suite | **Partial** — off by default and absent from `offline`; scope constraints not enforced or documented (Slice 6C deferred) |
| **Distribution Artifact Honesty** | 100% of HTML/zine artifacts contain zero network references and state their trust properties; published integrity recipe | Static audit | **Not started (Slice 7F)** |
| **Key Stewardship** | Verifying key published out-of-band; written succession/rotation plan; retraction path exercisable without the pack-signing seed | Docs + tamper suite | **Not started (Slice 7G)** — bus factor is currently 1 |
