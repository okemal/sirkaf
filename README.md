# sirkaf

An open-source, offline-first, zero-cloud, non-diagnostic mobile reference platform for cryptographically verified transgender healthcare standards and statutory legal gender-recognition procedures—built for legacy Android hardware (`minSdk 26`, `arm64-v8a` + `armeabi-v7a`, 2–3 GB RAM).

> **Naming Note:** The engineering specification currently uses the working codename **CompassKB (Alpha)** while final repository/brand naming (`sirkaf` vs. `CompassKB`) is finalized during pre-Phase 1 brainstorming.

## Non-Negotiable Boundaries

- **Informational Reference Only (Non-SaMD):** Pure SI unit conversions and attributed published reference ranges with non-diagnostic disclaimers—never personalized dosing, diagnosis, or treatment recommendations.
- **Offline-First & Zero-PHI:** Zero analytics, telemetry, crash SDKs, background network jobs, or persisted user lab/search history.
- **Per-Document Licensing:** Explicit `license` and `content_mode` (`verbatim_open` vs. `cited_summary`) YAML metadata enforced in CI so CC BY-NC-ND / all-rights-reserved guidelines are never bundled verbatim without written permission.

## Repository Structure

- [AGENTS.md](AGENTS.md) — Operating contract, crate safety invariants, verification gates, and known repo quirks for Antigravity CLI Orchestrator mode.
- [PLAN.md](PLAN.md) — Schedule-independent, gate-driven Alpha execution roadmap and acceptance scorecard.
- [project_proposal/main.tex](project_proposal/main.tex) — Full LaTeX Alpha engineering & safety review proposal (see [project_proposal/README.txt](project_proposal/README.txt)).
- [LICENSE](LICENSE) — GNU General Public License v3.0.

## Building the Project Proposal PDF

Requires TeX Live with `lualatex` (`Inter` and `Noto Sans Mono` fonts):

```bash
cd project_proposal
lualatex -interaction=nonstopmode main.tex
lualatex -interaction=nonstopmode main.tex
```

## Development Workflow

All changes follow a PR-gated branch workflow:

1. Create a focused feature branch from `main` (never commit directly to `main`).
2. Implement scoped changes adhering to [AGENTS.md](AGENTS.md) safety invariants and stop gates.
3. Run all applicable verification gates (LaTeX compilation check for proposal edits; Cargo, `clippy`, `deny`, `audit`, NDK, and tamper suites once Phase 1 scaffolds the workspace).
4. Push the branch and open a Pull Request against `main` for human review and approval.
