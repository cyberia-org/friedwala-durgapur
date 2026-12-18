# COCOMO II (2000) Report: Friedwala Durgapur

**Model:** COCOMO II.2000 Post-Architecture, nominal scale factors. Reference: [Google Maps listing](https://maps.app.goo.gl/YPCnp9AnoJWbwbYa7?g_st=ac).

## 1. Size (non-blank lines, measured)
| Module | Language | SLOC |
|---|---|---:|
| `crates/friedwala-core` (7 unit tests) | Rust | 158 |
| `crates/friedwala-wasm` | Rust | 17 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML/CSS/JS | 96 |
| Cargo manifests and CI/CD workflows | TOML/YAML | 78 |
| **Total** | | **349 (0.349 KSLOC)** |

## 2. Scale factors
Sum of SF = 18.97, so E = 0.91 + 0.01 × 18.97 = **1.0997**.

## 3. Effort and schedule
- A = 2.94, C = 3.67, EAF = 0.92 (strong tooling, no runtime dependencies).
- Effort = 2.94 × 0.349^1.0997 × 0.92 ≈ **0.85 person-months**.
- SE = 0.28 + 0.2 × (E − 0.91) = 0.3179. Schedule = 3.67 × 0.85^0.3179 ≈ **3.49 months** (nominal).
- Average staffing ≈ 0.24 FTE.

## 4. Summary
0.349 KSLOC, about 0.85 PM and 3.5 months nominal. Delivered in one AI-assisted sprint. COCOMO calibrates for far larger systems, so the figures are indicative only.
