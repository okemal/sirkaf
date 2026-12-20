# Sirkaf Security Policy

> **Why this matters:** Sirkaf serves transgender people — a marginalized
> community that is frequently targeted by hostile actors. Vulnerabilities here
> are not abstract: a signature-verification bypass could feed someone
> medically dangerous misinformation; a privacy leak could out a user against
> their will. We treat security reports with corresponding seriousness.

## Supported Versions

Sirkaf is pre-1.0 Alpha software. Security fixes are applied to `main` and
released in the next pre-release; there are no separate maintenance branches.

| Version | Supported |
| :--- | :--- |
| `main` (unreleased) | Yes — fixes land here first |
| `0.1.0-alpha.1` and later tagged releases | Yes, via a new pre-release |
| Anything older | No — update to the latest release |

## Reporting a Vulnerability

**Do not open a public GitHub issue, pull request, or discussion for an active
security or privacy vulnerability.**

Report privately via **GitHub Security Advisories**:
`Security` tab → **Report a vulnerability** on `okemal/sirkaf`
(this is GitHub's private, encrypted, maintainer-only channel).

Please include, where applicable:

1. A minimal reproducer (commands, malicious `.pack` + manifest pair, crafted
   query, or APK interaction sequence).
2. The affected surface: Rust crate (`sirkaf-safety`, `sirkaf-kb`,
   `sirkaf-core`, `sirkaf-ffi`), Android app (`android/`), CI
   (`.github/workflows/`), or KB pack distribution.
3. Impact assessment — especially whether user queries, lab values, RAG
   endpoint/bearer tokens, or the device's app list could be exposed, and
   whether the attack works in the zero-permission `offline` flavor.
4. Whether the issue is already public or being actively exploited.

You may report anonymously; GitHub Security Advisories do not require sharing
personal data, and we do not need your identity to fix a bug. **Reporter
privacy is protected**: we will not publish your name or details without
explicit permission, and we will never ask a reporter for information about
their own gender identity, transition, location, or app usage.

## Response Process

1. **Acknowledgement:** within 7 days (solo-maintainer project — we do not
   promise 24-hour SLAs we cannot keep).
2. **Triage & severity rating** using the matrix below; we will tell you if
   the report is accepted, declined, or needs more information.
3. **Fix on `main`**, with a regression test added to
   `./scripts/verify.sh` / `./scripts/verify-android.sh` or the Rust test
   suites so the class of bug cannot silently return.
4. **Coordinated disclosure:** we credit you (only with your explicit
   permission), publish a GitHub Security Advisory, and cut a patch pre-release.
   We aim for a 90-day maximum window and prefer faster disclosure once a fix
   ships.

### Severity / Prioritization

| Severity | Examples |
| :--- | :--- |
| **Critical** | Ed25519/SHA-256 verification bypass; any code execution via imported `.pack`, manifest, or FTS5 input; RAG response parser memory-safety bug |
| **High** | Unintended network egress in the `offline` flavor; any persisted PHI (lab value, query, schedule); `FLAG_SECURE` bypass exposing query screens; CI compromise path |
| **Medium** | DoS on legacy 2–3 GB devices via crafted inputs; dependency advisories with reachable attack paths; manifest/metadata spoofing in UI |
| **Low** | Hardening gaps with no demonstrated exploit path |

## Scope

**In scope:**
- All Rust workspace crates, the UniFFI layer, and the Kotlin Android app.
- `.github/workflows/`, `scripts/`, and build integrity (Gradle wrapper,
  `Cargo.lock`, `deny.toml`).
- Signed KB pack production and verification pipeline
  (`sirkaf-kb-cli`, `sirkaf-kb`).
- The optional `standard`-flavor guarded RAG HTTPS client — including *what
  it transmits* (query + up to 3 KB passages + optional bearer token) and
  endpoint validation.

**Out of scope (but still interesting as hardening feedback):**
- Vulnerabilities in a user's *chosen* RAG endpoint server or model — the
  endpoint is user-configured third-party infrastructure.
- Forensic extraction from an unlocked, rooted, or OS-compromised device
  (documented residual risk in `docs/threat-model.md` TM-04/TM-10).
- Google/GitHub account-level compromise of the *reporter* or *maintainer*
  account itself (report via GitHub support), though CI-hardening suggestions
  against maintainer-account takeover are welcome.
- Generic alpha-stage bugs with no security or privacy impact — file those as
   normal issues.

## Safe Harbor

Good-faith research that respects user privacy and follows this policy is
welcome. We will not pursue legal action against reporters who avoid
degrading service, accessing other people's data, or exfiltrating real user
content. There is currently no bug bounty program — this is a GPL-3.0
community project — but credited disclosure in release notes and the
changelog is offered.

## Hardening Expectations

The baseline defenses are documented in [`docs/threat-model.md`](docs/threat-model.md)
and enforced by the verification harnesses (`./scripts/verify.sh`,
`./scripts/verify-android.sh`). Reports that show a *bypass of an enforced
invariant* are prioritized over reports of theoretical violations of
non-goals.
