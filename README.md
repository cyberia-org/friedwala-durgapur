# Friedwala Durgapur

Landing page for **Friedwala Durgapur (Ariyan Adda)** – Stall No.17, IQ City Residential Complex, Mohunbagan Ave, Durgapur, West Bengal 713206.
[Google Maps](https://maps.app.goo.gl/YPCnp9AnoJWbwbYa7?g_st=ac)

Stack: Rust workspace (`friedwala-core` logic + tests, `friedwala-wasm` bindings) + static `web/`, deployed to the `gh-pages` branch by GitHub Actions.

> Name, address, hours, phone, website, rating and photo come from the Google Maps listing. Menu items and prices are **sample content** – confirm with the stall.

```
cargo test --workspace
wasm-pack build crates/friedwala-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```
Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
