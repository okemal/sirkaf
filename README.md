# Sirkaf

An open-source (`GPL-3.0`), offline-first, zero-cloud, non-diagnostic mobile reference platform for cryptographically verified transgender healthcare standards, deterministic harm-reduction pharmacology calculators, and statutory legal gender-recognition procedures—built for legacy Android hardware (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM).

> **Etymology:** ***Sirkaf*** means *"home / safe shelter"* in *Lubunca*, Türkiye's historic queer and trans cant. Initial reference packs target **English (`en`), Turkish (`tr`), Kurdish (`kmr` Kurmanji + `ckb` Sorani normalization), and Arabic (`ar` RTL)** across global pharmacology and Turkish statutory law (*TMK Madde 40*).

## Non-Negotiable Safety & Privacy Boundaries

- **Deterministic Calculators & Educational Harm Reduction (Non-SaMD):** Pure `#![forbid(unsafe_code)]` Rust engines handle clinical SI lab conversions, analytical 3-compartment pharmacokinetic population curves (with variability bands), and syringe-volume / dead-space / ester molecular-weight math with 10x decimal-error guards—never personalized prescribing or diagnoses. Optional LLMs only help search and explain vetted passages behind a fail-closed `(value, unit)` verifier.
- **First-Principles Mathematical & Medical Verification:** Every calculator equation, PK rate parameter, molecular mass, and clinical range requires primary peer-reviewed literature provenance, numerical stability verification, and explicit human review sign-off.
- **Per-Document Licensing & Zero Sourcing:** Explicit YAML 1.2 `license` and `content_mode` (`verbatim_open` vs. `cited_summary`) enforced in CI so CC BY-NC-ND / all-rights-reserved sources (WPATH SoC 8, UCSF, *Transfeminine Science*) are never copied verbatim without permission. Harm-reduction safety monitoring is included; grey-market vendor links and purchasing instructions are strictly forbidden.
- **Offline-First & Zero-PHI:** Zero analytics, telemetry, crash SDKs, background network jobs, or persisted user lab/calculator/search history.

## Repository Structure

- [AGENTS.md](AGENTS.md) — Operating contract, crate safety contracts, verification commands, mandatory human stop gates, and known repo quirks for Antigravity CLI Orchestrator mode.
- [PLAN.md](PLAN.md) — Schedule-independent, solo-viable / team-scalable Alpha roadmap and acceptance scorecard.
- [project_proposal/](project_proposal/) — Swiss-engineering LuaLaTeX Alpha Technical Specification (`sirkafreport.cls`, IEEE `biblatex`, `polyglossia`, `TikZ`/`PGFPlots`).
- [presentation/](presentation/) — Matching 16:9 LuaLaTeX Beamer presentation deck (`sirkafbeamer.sty`) + bilingual English/Turkish [SPEAKER_NOTES.md](presentation/SPEAKER_NOTES.md).
- [LICENSE](LICENSE) — GNU General Public License v3.0.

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
2. Implement scoped changes adhering to [AGENTS.md](AGENTS.md) safety invariants and human-confirmation stop gates.
3. Run all applicable verification gates (`make check` for TeX docs; Cargo, `clippy`, `deny`, `audit`, NDK, and tamper suites once Phase 1 scaffolds the workspace).
4. Push the branch and open a Pull Request against `main` for human review and approval.
