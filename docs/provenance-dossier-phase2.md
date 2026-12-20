# Sirkaf Phase 2 — Mathematical & Primary-Literature Provenance Dossier

> **Governance Gate:** `AGENTS.md` §1.2 & §4.2 (**Stop Gate #1**); `PLAN.md` Phase 2 Pre-Flight Check.
> **Status:** `APPROVED FOR ALPHA IMPLEMENTATION (2026-12-16)`
> **Precision Policy (Locked 2026-12-16):** When two accurate primary-source figures differ in precision, **prefer the higher precision** (exact IUPAC 2021 standard atomic weights).
> **Clinical Oversight Note:** Project lead approved molecular weights, conversion equations, and PK model verification against primary sources while explicitly noting non-specialist status; independent licensed-clinician review remains mandatory before any post-Alpha production release (`project_proposal` §4.4.1).

---

## 1. Clinical Laboratory SI Unit Conversion Factors & Non-Diagnostic Sanity Bounds

All small-molecule molar masses are verified against **PubChem PUG REST** (CIDs & molecular formulas) and calculated from **IUPAC 2021 conventional standard atomic weights** ($\text{C}=12.011$, $\text{H}=1.008$, $\text{O}=15.999$, $\text{N}=14.007$; Prohaska et al., *Pure Appl. Chem.* 2022).

| Analyte | PubChem CID / Formula | Exact IUPAC 2021 Molar Mass / Standard | Exact Conversion Formula (`sirkaf-safety`) | Non-Diagnostic Sanity-Check Bound (`ExtremeValueCheckUnit`) | Primary Provenance |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Estradiol ($E_2$)** | CID `5757` (`C18H24O2`) | `272.388 g/mol` | `1 pg/mL = 1000.0 / 272.388 pmol/L` (`≈ 3.67123368 pmol/L`) | `> 2,000 pg/mL` | IUPAC 2021; PubChem CID 5757; Kuhl 2005 (DOI `10.1080/13697130500148875`) |
| **Testosterone ($T$)** | CID `6013` (`C19H28O2`) | `288.431 g/mol` | `1 ng/dL = 10.0 / 288.431 nmol/L` (`≈ 0.03467034 nmol/L`); `1 ng/mL = 100 ng/dL` | `> 2,000 ng/dL` | IUPAC 2021; PubChem CID 6013; Hembree et al. 2017 (DOI `10.1210/jc.2017-01658`) |
| **Dihydrotestosterone (DHT)** | CID `10635` (`C19H30O2`) | `290.447 g/mol` | `1 ng/dL = 10.0 / 290.447 nmol/L` (`≈ 0.03442969 nmol/L`); `1 pg/mL = 1000.0 / 290.447 pmol/L` | `> 300 ng/dL` | IUPAC 2021; PubChem CID 10635 |
| **Prolactin** | ~23 kDa protein | WHO 3rd IS `84/500` | `1 ng/mL = 21.2 mIU/L` (`1 mIU/L = 1 uIU/mL`; assay calibration notice mandatory) | `> 200 ng/mL` | WHO 3rd International Standard 84/500 |
| **Creatinine** | CID `588` (`C4H7N3O`) | `113.120 g/mol` | `1 mg/dL = 10_000.0 / 113.120 umol/L` (`≈ 88.401697 umol/L`) | `> 10.0 mg/dL` | IUPAC 2021; PubChem CID 588 |
| **Potassium ($\text{K}^+$)** | Monovalent ion ($z=1$) | `39.0983 g/mol` | `1 mEq/L = 1.0 mmol/L` (exact identity) | `< 2.0` or `> 7.5 mmol/L` | IUPAC atomic weight |
| **Hematocrit (Hct)** | Dimensionless ratio | `% ↔ L/L` | `1 % = 0.01 proportion (L/L)` | `< 15%` or `> 70%` | SI hematology |
| **Hemoglobin (Hgb)** | Monomer `16,114.5 g/mol` | Mass concentration | `1 g/dL = 10.0 g/L`; `1 g/dL = 10_000.0 / 16_114.5 mmol/L` (`≈ 0.620559 mmol/L`) | `< 5.0` or `> 25.0 g/dL` | ICSH / AMA Manual of Style |
| **LH & FSH** | Glycoprotein | Identity | `1 mIU/mL = 1.0 IU/L` | `> 200 IU/L` | WHO International Standards |
| **SHBG / ALT / AST** | — | Single SI unit | Identity (`nmol/L`, `U/L`) | SHBG `> 500`; ALT/AST `> 1,000` | Standard clinical chemistry |

---

## 2. Ester Molecular Weights & Syringe Volume / Dead-Space / 10x Typo Guards

### 2.1 Approved PubChem & IUPAC 2021 Ester Molecular Weights

Active hormone mass fraction: $f_{\text{active}} = M_{\text{parent}} / M_{\text{ester}}$.

| Compound | PubChem CID | Formula | Exact IUPAC 2021 MW ($\text{g/mol}$) | Active Hormone Mass Fraction ($f_{\text{active}}$) |
| :--- | :--- | :--- | :--- | :--- |
| Free Estradiol ($E_2$) | `5757` | `C18H24O2` | `272.388` | `1.000000` (`100.00%`) |
| Estradiol Benzoate (EB) | `222757` | `C25H28O3` | `376.496` | `0.723482` (`72.35%`) |
| Estradiol Valerate (EV) | `13791` | `C23H32O3` | `356.506` | `0.764049` (`76.40%`) |
| Estradiol Enanthate (EEn) | `21070` | `C25H36O3` | `384.560` | `0.708311` (`70.83%`) |
| Estradiol Cypionate (EC) | `9403` | `C26H36O3` | `396.571` | `0.686858` (`68.69%`) |
| Estradiol Undecylate (EUn) | `19135` | `C29H44O3` | `440.668` | `0.618125` (`61.81%`) |
| Free Testosterone ($T$) | `6013` | `C19H28O2` | `288.431` | `1.000000` (`100.00%`) |
| Testosterone Propionate (TP) | `5995` | `C22H32O3` | `344.495` | `0.837257` (`83.73%`) |
| Testosterone Enanthate (TE) | `9416` | `C26H40O3` | `400.603` | `0.719992` (`72.00%`) |
| Testosterone Cypionate (TC) | `441404` | `C27H40O3` | `412.614` | `0.699033` (`69.90%`) |
| Testosterone Undecanoate (TU) | `65157` | `C30H48O3` | `456.711` | `0.631539` (`63.15%`) |

### 2.2 Volumetric Equations & Approved Sanity Guards

$$V_{\text{draw}} = \frac{D_{\text{ester}}}{C_{\text{vial}}}, \qquad V_{\text{consumed}} = V_{\text{draw}} + V_{\text{dead}}, \qquad D_{\text{active}} = D_{\text{ester}} \cdot f_{\text{active}}$$

- `TypoGuardAlert::PossibleTenfoldDecimalError` when $V_{\text{draw}} > 2.0\text{ mL}$.
- `TypoGuardAlert::HighInjectionVolumeReview` when $1.0\text{ mL} < V_{\text{draw}} \le 2.0\text{ mL}$.
- `TypoGuardAlert::None` when $0 \le V_{\text{draw}} \le 1.0\text{ mL}$.

---

## 3. Analytical 3-Compartment PK Solver & Approved Estradiol Presets

### 3.1 Cancellation-Free $3\times 3$ Matrix-Exponential Algorithm

For $\dot{\mathbf{x}} = \mathbf{A}\mathbf{x}$ with lower-bidiagonal $\mathbf{A}$ (diagonal $(-k_1, -k_2, -k_3)$, subdiagonal $(k_1, k_2)$):
1. Compute $\mathbf{E}(t) = \exp(\mathbf{A}t)$ via scaling-and-squaring ($s \ge 0$ such that $\max(k_i)t/2^s \le 2^{-4}$, 13th-order lower-triangular Taylor expansion, $s$ squarings).
2. For periodic steady state with interval $\tau > 0$ and bolus $\mathbf{b} = (D, 0, 0)^T$, solve $(\mathbf{I} - \mathbf{E}(\tau))\mathbf{x}_{\text{ss}}(0^+) = \mathbf{b}$ by exact 3-line forward substitution using cancellation-free diagonals $d_i = -\operatorname{expm1}(-k_i \tau) > 0$, then propagate $\mathbf{x}_{\text{ss}}(\tilde{t}) = \mathbf{E}(\tilde{t})\mathbf{x}_{\text{ss}}(0^+)$ for $\tilde{t} = t \bmod \tau$.
3. Exact cycle mean invariant: $C_{\text{ss,mean}} = \frac{(F/V_d)\,D}{k_3\,\tau}$ (verified via `proptest` mass-conservation integral checks, including confluent $k_1 = k_2 = k_3$ and near-confluent $|k_i - k_j| = 10^{-12}$ regimes where naive partial fractions fail).

### 3.2 Approved Injectable Estradiol Ester Presets

Cross-checked against primary clinical studies (Oriowo et al. 1980, Recio et al. 1986, Kuhl 2005, Sierra-Ramírez et al. 2011) and verified to `< 1e-12` relative error against MIT-licensed `WHSAH/estrannaise.js` on distinct rates while displaying realistic inter-individual biological variability bands (never overconfident mean-fit CIs):

| Preset | Evidence Quality | Parameters $(d, k_1, k_2, k_3)$ (`d` in `(pg/mL)/mg`, `k` in `d⁻¹`) | Inter-Individual Band |
| :--- | :--- | :--- | :--- |
| `EbIm` (Estradiol Benzoate) | `Moderate` | `(1893.1, 0.67, 61.5, 4.34)` | `0.60× – 1.65×` |
| `EvIm` (Estradiol Valerate) | `High` | `(478.0, 0.236, 4.85, 1.24)` | `0.60× – 1.65×` |
| `EcIm` (Estradiol Cypionate) | `High` | `(246.0, 0.0825, 3.57, 0.669)` | `0.60× – 1.65×` |
| `EenIm` (Estradiol Enanthate) | `ModerateLow` | `(191.4, 0.119, 0.601, 0.402)` | `0.55× – 1.75×` |
| `EunIm` (Estradiol Undecylate) | `LowHighUncertainty` | `(471.5, 0.01729, 6.528, 2.285)` | `0.50× – 2.00×` |

---

## 4. Phase 6B — Approved Injectable Testosterone Ester Presets

> **Governance Gate:** `AGENTS.md` §4.2 **Stop Gate #1** — draft dossier (anchor targets, methodology, evidence grades, variability bands) reviewed and explicitly approved by the project lead on **2026-12-20** ("Approve all four presets"); final fitted parameters and residual tables below are the implementation record. Concentrations are SI `nmol/L` (testosterone, IUPAC 2021: `1 nmol/L = 28.8431 ng/dL`).

### 4.1 Methodology

Identical cascade and cancellation-free solver as §3.1, with constrained phenomenological fits per ester:

1. **Terminal half-life pinned:** the slowest cascade rate is set to `ln2 / t½(terminal)` from the primary source. For oily-depot short/long esters the terminal phase is depot-limited (flip-flop: `k1` slowest for TP, TU); for TE the published anchors are only satisfiable with an elimination-limited terminal (`k3` slowest) — see §4.3.
2. **MRT identity:** for the 3-stage cascade, `AUMC/AUC = 1/k1 + 1/k2 + 1/k3` (hypoexponential mean), matching the published MRT anchors.
3. **AUC identity:** `AUC(∞) = (F/Vd)·D / k3` exactly (mass conservation), anchoring `d` given a published AUC; where no AUC exists (TP) or a single-dose Cmax is the stronger anchor (TU), `d` is set from that anchor instead, with the basis documented.
4. **Shape solve:** remaining rate(s) solved numerically (1-D bisection / guarded 2-D least squares) against published `Cmax`/`tmax`, with hard shape guards rejecting degenerate spike solutions.

### 4.2 Approved parameters (`d` in `(nmol/L)/mg`, `k` in `d⁻¹`)

| Preset | Evidence Quality | Parameters `(d, k1, k2, k3)` | Inter-Individual Band |
| :--- | :--- | :--- | :--- |
| `TeIm` (Testosterone Enanthate) | `High` | `(0.254436, 0.592006, 3.137755, 0.154033)` | `0.60× – 1.65×` |
| `TcIm` (Testosterone Cypionate) | `Moderate` | identical to `TeIm` (crossover equivalence) | `0.60× – 1.65×` |
| `TpIm` (Testosterone Propionate) | `ModerateLow` | `(2.382059, 0.866434, 100.0, 2.977573)` | `0.55× – 1.75×` |
| `TuIm` (Testosterone Undecanoate, tea-seed oil) | `LowHighUncertainty` | `(0.852715, 0.033165, 0.552844, 0.597682)` | `0.50× – 2.00×` |

### 4.3 Anchor verification & residuals

**TeIm — primary: Nieschlag et al. 1976** (250 mg IM, 7 hypogonadal men; compartmental fit re-reported in Behre & Nieschlag, *Testosterone*, Springer 1998, ch. 14, Table 14.2; cross-cited by Gooren 2003, *World J Urol*):

| Anchor | Published | Model | Residual |
| :--- | :--- | :--- | :--- |
| Cmax | 39.4 nmol/L (≈1,136 ng/dL) | 39.40 nmol/L | exact (fit) |
| Terminal t½ | 4.5 d | 4.500 d | exact (pinned) |
| MRT | 8.5 d | 8.50 d | exact (identity) |
| AUC | 9,911 nmol·h/L | 9,910 nmol·h/L | −0.01% (rounding) |
| tmax | "10 h" (see note) | 3.44 d | documented conflict (below) |
| Day-14 level | ≈370 ng/dL (Behre et al. 2004 3rd-ed. re-analysis) | 301 ng/dL | −19% (cross-analysis, informational) |
| Sub-normal by day 16–18 | yes | 222 ng/dL @ d16 | ✓ |
| Cavg,ss 250 mg q21d | — (model output) | 19.66 nmol/L (567 ng/dL) | consistent with "45–55% of interval in normal range" |

> **tmax conflict note:** the published triple (tmax 10 h, t½ 4.5 d, MRT 8.5 d) is **internally inconsistent for any Bateman-family model** — the 2-compartment fit implied by MRT+t½ alone (kₐ ≈ 0.4975, kₑ = 0.154) peaks at ≈3.4 d, so "tmax = 10 h" almost certainly reflects the first early post-injection sample. Other re-analyses report TE peaks at 24–72 h. The fit pins the four solid moment anchors (Cmax, t½, MRT, AUC) and accepts the model-consistent tmax of 3.44 d; the choice of elimination-limited terminal (k₃ slowest, depot k₁ t½ ≈ 1.17 d matching the 1976 fit's kₐ ≈ 0.5 semantics) is documented here.

**TcIm — primary: Schulte-Beerbühl & Nieschlag 1980** (*Fertil Steril* 33:201–203, PMID 7353699; TE vs TC human crossover): serum profiles "at no point significantly different" → identical parameters to `TeIm`. The FDA-label 8-day t½ for cypionate is recorded as a labeling-vs-kinetics discrepancy (kinetic studies put both esters at ≈4.5–5 d).

**TpIm — primary: Nieschlag & Behre, *Andrology* (Springer 2010) ester table + Fujioka et al. 1986** (*JCEM* 63:1361–1366, human GC-MS, 25 mg deuterated TP IM):

| Anchor | Published | Model | Residual |
| :--- | :--- | :--- | :--- |
| Terminal t½ | 0.8 d (≈19–24 h) | 0.800 d | exact (pinned) |
| MRT | 1.5 d | 1.50 d | exact (identity) |
| tmax | ≈14 h (Behre et al. 2004, via CIA 2008 review) | 14.3 h | +2% |
| Cmax @ 50 mg | no primary value (Fujioka measured **ester** levels, 2–4 ng/mL 3–36 h, not T Cmax) | 20.9 nmol/L (602 ng/dL) | calibration output |
| Elevated ~48 h @ 25–50 mg (Nieschlag 1976 dose-ranging; Fujioka) | ~48 h | C(1 d)=524, C(2 d)=248 ng/dL @ 50 mg | ≈1.2–1.5 d above LLN (band covers) |
| Baseline ~day 4 @ 100 mg (Anderson 1993) | ~day 4 | C(4 d)=89 ng/dL @ 100 mg | ✓ |

> **`d` calibration basis (TP):** with t½, MRT, and tmax pinned, the tmax curve family is nearly flat in the remaining split; the published **duration** anchors select the long-tail branch (fast middle transit, k₂ = 100 d⁻¹; EB uses k₂ = 61.5 d⁻¹ — in-family). `d` is then calibrated so the classic **50 mg q48h** regimen yields `Cavg,ss = 20 nmol/L` exactly (mid-eugonadal), which is the honest substitute for the absent primary Cmax/AUC.

**TuIm — primary: Behre et al. 1999** (*Eur J Endocrinol* 140:414–419, PMID 10229906; 1000 mg IM tea-seed-oil Phase I) + Nebido assessment:

| Anchor | Published | Model | Residual |
| :--- | :--- | :--- | :--- |
| Terminal t½ (tea seed) | 20.9 ± 6.0 d | 20.90 d | exact (pinned) |
| Cmax (1st 1000 mg injection) | ≈38 nmol/L (Nebido label, day 7) | 38.0 nmol/L | exact (fit) |
| tmax | 7–13 d (label day 7; *Andrology* 2010 table 13.0 d) | 8.0 d | within window |
| MRT | 34.9 d | 33.6 d | −3.6% |
| Lower-normal by days 50–60 | yes | C(50 d) = 10.2 nmol/L | ✓ (emergent match) |
| Cavg,ss q10wk (cross-formulation) | 17.2 nmol/L (Wang et al. 2010, **castor** 750 mg, n=117) | 20.4 nmol/L | +18% (formulation/dose caveat) |
| ss trough q10wk (cross-formulation) | 11.8 nmol/L (Wang, castor) | 5.8 nmol/L | castor-vs-tea-seed tail difference (documented) |

> **TU formulation caveats:** the preset is parameterized on the **tea-seed-oil (Nebido) formulation** dominant in Sirkaf's EU/TR context; the US castor-oil analogue (Aveed) has t½ 33.9 d and a flatter tail (Wang 2010), which the `0.50× – 2.00×` band is intended to span. Primate corroboration (Partsch et al. 1995, *EJE* 132:514–519) is consistent in ordering but is **not** used as a fit anchor.

### 4.4 Honest limitations

1. **All four presets are fit to (cis) male hypogonadal/normal populations.** No trans-specific injectable testosterone-ester PK datasets exist; inter-individual variability bands (0.50×–2.00× widest for TU) are the designed mitigation, and all outputs remain educational, non-prescriptive population curves.
2. **No estrannaise-equivalent secondary benchmark exists for testosterone** — the secondary cross-check is the same authors' own computer re-analysis (Behre & Nieschlag 1998 ch. 11 / *Andrology* 2010) of the same primary datasets, plus the closed-form distinct-rate Bateman steady-state identity in the test suite.
3. Numerical regression coverage: anchor tests (`testosterone_presets_match_primary_literature_anchors`), closed-form Bateman cross-validation at <1e-9 relative for all four presets (`testosterone_presets_match_distinct_rate_bateman_reference`), and the near-confluent TuIm `(k2, k3)` pair added to the confluent cancellation suite.

> **Deferred Scope (Decision #4, resolved 2026-12-20):** Testosterone ester **SI lab conversion, ester MW, and syringe-volume calculations** were included in Alpha from Phase 2; **testosterone PK curve simulation** was deferred until primary clinical pharmacokinetic fit datasets were obtained and verified. That verification is now complete — see **§4** (Stop Gate #1 re-approval 2026-12-20).
