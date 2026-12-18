# Software Design Document (SDD): Friedwala Durgapur

## 1. Purpose and scope
A single-page, mobile-first landing page for **Friedwala Durgapur (Ariyan Adda)**, a fast food restaurant at Stall No.17, IQ City Residential Complex, Mohunbagan Ave, Durgapur, West Bengal 713206.

## 2. Data sources
| Data | Source |
|---|---|
| Name, category, address, plus code, hours (12 PM - 10 PM), phone (093331 55333), website (friedwala.com), rating (5.0), photo | Google Maps listing |
| Menu items and prices | **Sample content**, because the listing has no menu. To be replaced with real data. |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> friedwala-wasm --uses--> friedwala-core
```
- **friedwala-core**: pure Rust, no dependencies. It holds listing constants, `MENU`, `by_category`, `order_total` and `menu_json`. It has unit tests.
- **friedwala-wasm**: thin `#[wasm_bindgen]` wrappers (`menu_json`, `order_total`, `address`, `phone`).
- **web/**: static page. `app.js` loads the WASM and falls back to an embedded JS menu if loading fails.
- **CI** (`ci.yml`): fmt, clippy `-D warnings`, tests, wasm32 check. **Deploy** (`pages.yml`): `wasm-pack` build, then publish `web/` to `gh-pages`.

## 4. UI design
Sections: hero (photo, rating), menu (category tabs, add-to-estimate, total), about, visit (hours, phone, website, plus code, Maps button). The layout is a single column, responsive, with a dark warm theme.

## 5. Quality attributes
Mobile friendly (viewport meta, fluid type, tap-sized controls). Accessible (alt text, tab roles). No third-party runtime dependencies. Order total is an estimate only.

## 6. Risks
Sample menu may be mistaken for real prices (mitigated by on-page notice). Hours come from Maps and may change.
