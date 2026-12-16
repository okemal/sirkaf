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

> **Deferred Scope (Decision #4):** Testosterone ester **SI lab conversion, ester MW, and syringe-volume calculations** are included in Alpha; **testosterone PK curve simulation** remains deferred until primary clinical pharmacokinetic fit datasets (Schulte-Beerbühl & Nieschlag 1980; Behre & Nieschlag 1998) are obtained and verified.
