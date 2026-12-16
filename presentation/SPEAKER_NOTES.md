# Sirkaf (Alpha) — December 21 Presentation Speaker Notes & Bilingual Q&A Guide

> **Format:** 8 core slides + 3 appendix backup slides (`presentation/main.pdf`, 16:9 LuaLaTeX Beamer).
> **Audience:** Course Project Supervisor (approval) + Peers (optional recruitment of 1–2 co-leads).
> **Language:** English presentation with Turkish Q&A technical clarifications prepared below.

---

## 1. Time Pacing Scripts

### Fast 5-Minute Cut (~35s/slide)
- **Slide 1 (25s):** Introduce **Sirkaf** (*Lubunca* for "home / safe shelter"): an open-source (`GPL-3.0`), offline-first Android reference and deterministic pharmacology calculator platform for transgender healthcare and legal recognition on legacy 2–3 GB RAM phones.
- **Slide 2 (40s):** State the 4 concrete engineering failures: network surveillance/censorship, 32-bit legacy phone OOM crashes, LLM clinical/volumetric math hallucinations (unit swaps, 10x syringe errors), and multilingual/statutory staleness across English, Turkish, Kurdish, and Arabic.
- **Slide 3 (40s):** Emphasize strict **non-SaMD** boundaries (zero prescribing, zero vendor/sourcing links, zero PHI) and the 7 deliberate cuts keeping total Alpha scope `< 4.5k LOC`.
- **Slide 4 (45s):** Walk the trust diagram: `#![forbid(unsafe_code)]` pure Rust core isolated from `sirkaf-ffi` (UniFFI), dual `offline` (zero `INTERNET` permission) vs. `standard` APK flavors, deterministic Ed25519 + anti-rollback `.pack` supply chain, and per-document copyright compliance.
- **Slide 5 (45s):** Highlight deterministic calculators (`sirkaf-safety`): SI lab conversions, syringe-volume/MW stoichiometry with 10x typo guards, and analytical 3-compartment PK ODE curves evaluated via confluent divided differences + `expm1` steady state—with mandatory human primary-literature sign-off.
- **Slide 6 (40s):** Show our empirical SQLite 3.55 finding (`SAĞLIK` vs. `sağlık`, Kurmanji cross-keyboard `ı`, Arabic harakat, `1e-6` IDF floor) solved by pure-Rust shadow-column normalization, plus the fail-closed `(value, unit)` post-LLM verifier.
- **Slide 7 (35s):** Point to the 5 gate-driven phases and hard quantitative scorecard (`<= 15 MB` APK, `<= 50 ms` P95 FTS5, `<= 60 MB` RAM, `0` offline PCAP packets).
- **Slide 8 (30s):** Close with the 3 decoupled workstreams: solo-shippable sequentially today, with two self-contained co-lead seats open (and Workstream C Kotlin/Android needing zero prior Rust).

### Standard 8-Minute Cut (~55–65s/slide)
Add depth on:
- **Slide 4:** Mention why 2026 crate audits caught `serde_yaml` (`RUSTSEC-2024-0320` $\to$ `serde_norway`), `ureq` default `aws-lc-rs` ($\to$ `ring`), and `rusqlite` `ffi-sqlite-wasm-rs`.
- **Slide 5:** Explain why naive Bateman partial fractions fail numerically when $k_i \approx k_j$ and how `proptest` checks mass conservation $k_3 \int_0^\tau E_{2,\mathrm{ss}}(t)\,\mathrm{d}t = (F/V_d) d_{\mathrm{active}}$.
- **Slide 6:** Mention the Turkish Civil Code *TMK Madde 40* 2018 Constitutional Court (*AYM*) ruling as a real example of why 180-day statutory TTL decay and offline clock-skew checks matter.

---

## 2. Anticipated Supervisor & Student Q&A (English + Turkish)

### Q1. Medical Liability / SaMD Risk (*Tıbbi Sorumluluk ve SaMD Sınırı*)
- **English:** *"We explicitly remain outside Software as a Medical Device (SaMD / FDA non-device CDS / EU MDR) by never diagnosing, prescribing, or recommending individualized dosages. Every calculator performs deterministic physical/pharmacokinetic math on user-entered inputs with population variability bands and non-diagnostic disclaimers, and every constant requires primary peer-reviewed literature provenance plus human sign-off."*
- **Turkish:** *"Uygulama kesinlikle tanı koymuyor, kişiye özel doz önermiyor veya reçete üretmiyor; bu yüzden Tıbbi Cihaz Yazılımı (SaMD) kapsamı dışında, yalnızca bilgilendirici referans ve deterministik matematiksel hesaplama sınırında kalıyor. Tüm sabitler birincil hakemli tıbbi literatürle doğrulanıp insan onayıyla kilitleniyor."*

### Q2. DIY HRT Harm-Reduction Ethics (*DIY HRT Zarar Azaltma Etiği ve Yasal Sınır*)
- **English:** *"People locked out of clinical care already rely on fragmented web guides and risk 10x syringe-reading overdoses or unmonitored bloodwork. Sirkaf provides evidence-based harm reduction—bloodwork safety panels, sterile injection hygiene, exact volume math, and controlled-substance legal warnings—while strictly forbidding grey-market vendor names, purchasing links, or customs-evasion advice."*
- **Turkish:** *"Klinik erişimi kısıtlı bireyler dağınık kaynaklardan kaynaklı 10 kat enjektör hacim hatası veya kan tahlili takipsizliği riski yaşıyor. Sirkaf kesinlikle satıcı/tedarikçi linki veya yasadışı temin bilgisi barındırmıyor; yalnızca bilimsel zarar azaltma (kan tahlili güvenliği, steril enjeksiyon, hacim/birim doğrulama ve yasal uyarılar) sunuyor."*

### Q3. Can One Student Deliver This Solo? (*Tek Başına Yetiştirebilir misin?*)
- **English:** *"Yes—by cutting on-device C++ LLMs, OCR, custom servers, and persisted user databases, total Alpha hand-written code is bounded to roughly 3.5k–4.5k LOC across 5 focused Rust crates and a thin 3-screen Kotlin shell. The architecture is solo-executable sequentially and cleanly partitioned into 3 crate workstreams if 1 or 2 teammates join."*
- **Turkish:** *"Evet—cihaz içi C++ LLM, OCR, özel sunucu ve kalıcı kullanıcı veritabanı gibi yüksek riskli bileşenleri bilinçli olarak kestik. Alpha toplamda ~3.500–4.500 satır modüler kodla sınırlı; tek kişi sıralı olarak tamamlayabiliyor, 1–2 arkadaş katılırsa da çakışma olmadan paralel çalışabiliyoruz."*

### Q4. Why Not Flutter/React Native or a Cloud LLM App? (*Neden Flutter veya Bulut Tabanlı Uygulama Değil?*)
- **English:** *"Cross-platform engines add Skia/JS runtime overhead that breaks our `<= 15 MB` split APK and `<= 60 MB` idle RAM budgets on 2–3 GB Android 8/9 devices, and cloud backends create surveillance/seizure risks. A shared Rust core over UniFFI with a thin native Kotlin shell gives memory safety, OS RTL/TalkBack accessibility, and zero network footprint."*
- **Turkish:** *"Çapraz platform çatıları 2–3 GB RAM'li eski Android 8/9 cihazlarda hem 15 MB APK hem 60 MB bellek sınırını aşıyor; bulut sunucular ise gizlilik ve sansür riski yaratıyor. UniFFI üzerinden saf Rust çekirdeği + ince yerel Kotlin arayüzüyle sıfır ağ trafiği ve yüksek performans sağlıyoruz."*

### Q5. Why Pure-Rust FTS5 Normalization Instead of Built-in SQLite? (*Neden SQLite Yerleşik `unicode61` Yetmedi?*)
- **English:** *"We empirically tested SQLite 3.55: `unicode61 remove_diacritics 2` fails to match Turkish `SAĞLIK` with `sağlık` (dotless `ı`), fails Kurmanji queries typed on Turkish keyboards, ignores Arabic diacritics/hamza/tatweel, and clamps BM25 IDF to `1e-6` above 50% document frequency. Pre-normalizing indexed shadow columns in pure safe Rust fixes all four languages without `unsafe` C tokenizers."*
- **Turkish:** *"SQLite 3.55 üzerinde doğrudan test ettik: yerleşik `unicode61` Türkçede `SAĞLIK` ile `sağlık` kelimelerini (noktasız `ı` yüzünden) eşleştirmiyor, Türkçe klavyeyle yazılan Kurmanci sorguları ve Arapça hareke/elif farklarını yakalayamıyor. Saf Rust normalizasyonuyla `unsafe` C kodu yazmadan dört dilde kesin eşleşme sağlıyoruz."*

### Q6. Legal Data Currency — *TMK Madde 40* (*Yasal Mevzuat Güncelliği*)
- **English:** *"For Turkish statutory law (`TMK Art. 40`), legal entries carry a 180-day TTL and explicitly cite both Law No. 4721 and the 2018 Constitutional Court annulment (`AYM E. 2017/130, K. 2017/165`) removing permanent sterility—preventing stale pre-2018 guidance."*
- **Turkish:** *"4721 sayılı Türk Medeni Kanunu Madde 40 kayıtlarında 180 günlük güncellik süresi (TTL) uyguluyoruz ve üreme yeteneğinden yoksunluk şartını iptal eden 2018 Anayasa Mahkemesi kararını açıkça kaynak gösteriyoruz; süresi dolan veya cihaz saati kaymış kayıtlar sarı uyarı alır ve AI bağlamından dışlanır."*

---

## 3. 20-Second Closing Teammate Pitch

> *"The full engineering specification, threat model, and crate architecture are already audited and live on GitHub (`okemal/sirkaf`). I'm building Sirkaf either way—if one or two people want to co-lead an isolated subsystem in applied Rust cryptography/multilingual search, numerical pharmacology, or privacy-hardened Kotlin/Android (no Rust experience required), talk to me right after class."*
