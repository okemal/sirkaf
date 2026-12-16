# Sirkaf

An open-source (`GPL-3.0`), offline-first, zero-cloud, non-diagnostic mobile reference platform for cryptographically verified transgender healthcare standards, deterministic harm-reduction pharmacology calculators, and statutory legal gender-recognition procedures—built for legacy Android hardware (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM).

> **Etymology:** ***Sirkaf*** means *"home / safe shelter"* in *Lubunca*, Türkiye's historic queer and trans cant. Initial reference packs target **English (`en`), Turkish (`tr`), Kurdish (`kmr` Kurmanji + `ckb` Sorani normalization), and Arabic (`ar` RTL)** across global pharmacology and Turkish statutory law (*TMK Madde 40*).

## Non-Negotiable Safety & Privacy Boundaries

- **Deterministic Calculators & Educational Harm Reduction (Non-SaMD):** Pure `#![forbid(unsafe_code)]` Rust engines handle clinical SI lab conversions, analytical 3-compartment pharmacokinetic population curves (with variability bands), and syringe-volume / dead-space / ester molecular-weight math with 10x decimal-error guards—never personalized prescribing or diagnoses. Optional LLMs only help search and explain vetted passages behind a fail-closed `(value, unit)` verifier.
- **First-Principles Mathematical & Medical Verification:** Every calculator equation, PK rate parameter, molecular mass, and clinical range requires primary peer-reviewed literature provenance, numerical stability verification, and explicit human review sign-off.
- **Per-Document Licensing & Zero Sourcing:** Explicit YAML 1.2 `license` and `content_mode` (`verbatim_open` vs. `cited_summary`) enforced in CI so CC BY-NC-ND / all-rights-reserved sources (WPATH SoC 8, UCSF, *Transfeminine Science*) are never copied verbatim without permission. Harm-reduction safety monitoring is included; grey-market vendor links and purchasing instructions are strictly forbidden.
- **Offline-First & Zero-PHI:** Zero analytics, telemetry, crash SDKs, background network jobs, or persisted user lab/calculator/search history.

## AI-Assisted Development Disclosure

In the interest of complete transparency with the Free and Open Source Software (FOSS) community and Sirkaf's users:

- **Honest Disclosure:** Substantial portions of Sirkaf's initial Alpha codebase (Rust crates, Android client, tests, CI scripts, and documentation) were drafted with the assistance of Large Language Models (LLMs) under human architectural direction, code review, physical-device testing, and PR-gated approval.
- **Why We Disclose Openly:** We recognize and respect that many FOSS developers and users hold serious, valid concerns about LLM-assisted code—including correctness, maintainability, subtle security bugs, and licensing provenance. We choose to disclose AI involvement upfront rather than obscure it.
- **Verification & Safety Controls:** Because LLM output must never be trusted by default—especially in a healthcare and legal reference tool—every change is subject to strict deterministic and human-in-the-loop gates:
  - Compile-time and runtime hardening (`#![forbid(unsafe_code)]` on all pure-logic crates, `overflow-checks = true` in release, `cargo clippy -D warnings`, `cargo deny`, `cargo audit`, `aapt2` zero-permission audits on the `offline` flavor, and 16 KB ELF alignment checks).
  - Property-based testing (`proptest` for pharmacokinetic confluent-ODE stability and mass conservation), cryptographic tamper/anti-rollback tests, and adversarial mock-LLM verification harnesses.
  - Primary peer-reviewed literature provenance dossiers ([docs/provenance-dossier-phase2.md](docs/provenance-dossier-phase2.md)) and explicit human sign-off before locking any clinical constant, calculator equation, signing key, or Android permission.
  - Strict copyright separation so NC-ND and all-rights-reserved guidelines are never copied verbatim.
- **Independent Human Audits Welcome:** Human code reviews, pharmacological/legal verification, native-speaker translations (`tr`, `kmr`, `ckb`, `ar`), and clean-room improvements are warmly encouraged. See [CONTRIBUTING.md](CONTRIBUTING.md) for our contributor AI-disclosure and verification policy.

## Community & Governance

- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — Strict zero-tolerance policy against transphobia, homophobia, queerphobia, racism, xenophobia, sexism, ableism, harassment, doxxing, and unsafe sourcing/prescribing.
- [CONTRIBUTING.md](CONTRIBUTING.md) — Contributor workflow, honest AI-assistance disclosure policy, clinical/legal provenance rules, and private security vulnerability reporting.

## Repository Structure

- [AGENTS.md](AGENTS.md) — Model-agnostic operating contract, crate safety contracts, verification commands, mandatory human stop gates, and known repo quirks for agents and contributors.
- [PLAN.md](PLAN.md) — Schedule-independent, solo-viable / team-scalable Alpha roadmap and acceptance scorecard.
- [VERSION](VERSION) & [CHANGELOG.md](CHANGELOG.md) — Semantic Versioning 2.0.0 single source of truth (`VERSION`, synchronized with `Cargo.toml` and `android/app/build.gradle.kts` in CI) and Keep a Changelog 1.1.0 release history.
- [Cargo.toml](Cargo.toml), [rust-toolchain.toml](rust-toolchain.toml), [deny.toml](deny.toml) — Pinned Rust workspace manifest (`GPL-3.0-only`, release `overflow-checks = true`), toolchain/NDK target pin, and `cargo-deny` license/ban policy.
- [crates/](crates/) — Five-crate Rust workspace: `sirkaf-safety` (pure math/TTL/verifier contracts, `#![forbid(unsafe_code)]`), `sirkaf-kb` (YAML 1.2 + SQLite FTS5 schema & Ed25519 boundary), `sirkaf-core` (deterministic router, offline pack engine & feature-gated `rag-https`), `sirkaf-ffi` (thin Mozilla UniFFI shim), and `sirkaf-kb-cli` (`serde_norway` YAML 1.2 compiler/validator).
- [android/](android/) — Thin native Kotlin Android client (`minSdk 26`, `arm64-v8a` + `armeabi-v7a` split APKs; air-gapped `offline` flavor with **0 permissions** and `rag-https` compiled out, plus opt-in `standard` flavor with `INTERNET` only and AI disabled by default; `FLAG_SECURE`, Zero-PHI volatile inputs, lightweight Markdown rendering, `en`/`tr`/`kmr`/`ar` RTL + dark mode).
- [docs/](docs/) — Normative Phase 1 [regulatory-boundary.md](docs/regulatory-boundary.md) and [threat-model.md](docs/threat-model.md), Phase 2 [provenance-dossier-phase2.md](docs/provenance-dossier-phase2.md), Phase 3 [phase3-android-qa.md](docs/phase3-android-qa.md), Phase 4 [phase4-rag-qa.md](docs/phase4-rag-qa.md), Phase 5 [phase5-alpha-audit.md](docs/phase5-alpha-audit.md), and [release-signing-and-obtainium.md](docs/release-signing-and-obtainium.md).
- [tests/fixtures/](tests/fixtures/) — Declarative 125-case Phase 5 adversarial safety, clinical, PK, emergency, and post-LLM grounding suite (`adversarial_vectors.json`).
- [fastlane/metadata/android/](fastlane/metadata/android/) — F-Droid & Obtainium store metadata.
- [scripts/verify.sh](scripts/verify.sh), [scripts/verify-android.sh](scripts/verify-android.sh) & [.github/workflows/ci.yml](.github/workflows/ci.yml) — Closed-loop verification harnesses (`fmt`, `test`, `proptest`, `clippy -D warnings`, `cargo deny`, `cargo audit`, dual-ABI `arm64-v8a`/`armeabi-v7a` NDK build, dual-flavor Android `offline`/`standard` APK/permission/Zero-PHI checks, and 16 KB ELF alignment audit).
- [project_proposal/](project_proposal/) — Swiss-engineering LuaLaTeX Alpha Technical Specification (`sirkafreport.cls`, IEEE `biblatex`, `polyglossia`, `TikZ`/`PGFPlots`).
- [presentation/](presentation/) — Matching 16:9 LuaLaTeX Beamer presentation deck (`sirkafbeamer.sty`) + bilingual English/Turkish [SPEAKER_NOTES.md](presentation/SPEAKER_NOTES.md).
- [LICENSE](LICENSE) — GNU General Public License v3.0.

## Running Verification Gates

```bash
# Full Rust workspace, supply-chain, and dual-ABI Android NDK verification
./scripts/verify.sh

# Android offline + standard unit tests, dual-ABI split APKs, permission & 16 KB ELF checks
./scripts/verify-android.sh
```

## Building the Specification Report & Presentation Slides

Requires TeX Live 2024–2026 with `lualatex`, `biber`, `latexmk`, and `STIX Two` / `IBM Plex` / `Noto Sans Arabic` fonts:

```bash
# Technical Specification Report (outputs project_proposal/main.pdf)
cd project_proposal && make check

# 16:9 Beamer Presentation Deck (outputs presentation/main.pdf)
cd presentation && make check
```

Run `make distclean` inside either directory to remove generated build files and PDFs.

## Development Workflow

All changes follow a PR-gated branch workflow:

1. Create a focused feature branch from `main` (never commit directly to `main`).
2. Implement scoped changes adhering to [AGENTS.md](AGENTS.md) safety invariants and human-confirmation stop gates, and record notable changes under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
3. Run all applicable verification gates (`./scripts/verify.sh`, `./scripts/verify-android.sh`, and `make check` for TeX docs).
4. Push the branch and open a Pull Request against `main` for human review and approval.
