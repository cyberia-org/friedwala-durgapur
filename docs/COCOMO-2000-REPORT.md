# COCOMO II.2000 & COCOMO 81 Engineering Report — `Friedwala Durgapur`

- **Repository:** https://github.com/cyberia-org/friedwala-durgapur
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/friedwala-durgapur/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/YPCnp9AnoJWbwbYa7?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 213 | 18 | 4 | **191** |
| Web Frontend (`web/`) | 3 | 120 | 0 | 2 | **118** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 64 | 11 | 0 | **53** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **369** |
| **All Tracked Text Total** | **17** | — | — | — | **443** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.369$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.369 | 0.84 | 128.1 | 2.34 | 0.36 | **$9,485** | **8,06,192** |
| Basic COCOMO 81 — Semi-Detached | 0.369 | 0.98 | 149.3 | 2.48 | 0.40 | **$11,057** | **9,39,810** |
| COCOMO II.2000 — Nominal | 0.369 | 0.98 | 149.3 | 3.65 | 0.27 | **$11,057** | **9,39,843** |
| COCOMO II.2000 — Classical Calibrated | 0.369 | 0.49 | 74.6 | 2.96 | 0.17 | **$5,525** | **4,69,619** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.369 | 0.23 | 35.2 | 2.40 | 0.10 | **$2,607** | **2,21,560** |

### B. All Tracked Text ($K = 0.443$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.443 | 1.02 | 155.2 | 2.52 | 0.41 | **$11,491** | **9,76,752** |
| Basic COCOMO 81 — Semi-Detached | 0.443 | 1.21 | 183.2 | 2.67 | 0.45 | **$13,568** | **11,53,301** |
| COCOMO II.2000 — Nominal | 0.443 | 1.20 | 182.5 | 3.89 | 0.31 | **$13,518** | **11,49,071** |
| COCOMO II.2000 — Classical Calibrated | 0.443 | 0.59 | 90.0 | 3.13 | 0.19 | **$6,664** | **5,66,442** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.443 | 0.28 | 42.0 | 2.53 | 0.11 | **$3,108** | **2,64,161** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **369 SLOC** (`10` files) | **443 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **0.98 PM** · 3.65 mo · **$11,057** (`9,39,843 INR`) | 1.20 PM · 3.89 mo · **$13,518** (`11,49,071 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.49 PM** · 2.96 mo · **$5,525** (`4,69,619 INR`) | 0.59 PM · 3.13 mo · **$6,664** (`5,66,442 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.23 PM** · 2.40 mo · **$2,607** (`2,21,560 INR`) | 0.28 PM · 2.53 mo · **$3,108** (`2,64,161 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/friedwala-durgapur`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/friedwala-durgapur`](https://github.com/cyberia-org/friedwala-durgapur) (Public, `284 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.27 MB** (`277.2 KB`) |
| **Raw Brain On-Disk Footprint** | 0.77 MB (`792.7 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **17,334** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.75 KB/SLOC` (`47.0 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `0.98x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,607** (`2,21,560 INR`, `0.23 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.32% share)** | **$1** (`95 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 134.5 KB | 0.13 MB | 48.5% |
| Steps, Tasks & Messages | 45.2 KB | 0.04 MB | 16.3% |
| Scratch Scripts (`scratch/`) | 32.5 KB | 0.03 MB | 11.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 65.0 KB | 0.06 MB | 23.4% |

<!-- END_BRAIN_DATA_ADDENDUM -->
