# ui

The native trading app: a Tauri shell (Rust) around a Leptos (Rust → WASM) frontend, compiled to a single `.exe` and packaged as a `.msi` via WiX. Fixed window (1440×900, `resizable: false`) — not user-resizable by design, so layout bugs surface at the sizes actually tested rather than hiding at an arbitrary one.

Rewritten from React on 2026-09-25 as part of the owner-mandated architecture pivot — see root `CLAUDE.md`'s "Native app (`ui/`)" section for the full context.

## Structure

- `src/pages/` — one route per file, all nine real (`home_page.rs`, `dashboard_page.rs`, `markets_page.rs`, `portfolio_page.rs`, `newsfeed_page.rs`, `info_hub_page.rs`, `algorithms_page.rs`, `mlops_page.rs`, `settings_page.rs`)
- `src/handlers/` — one handler per data domain, each owning its `ApiClient` (java/python base URL), mock-vs-live branching, and mock data — the isolation layer between a page and the network, mirrored from the backend's Handler/Router split
- `src/components/` — `layout/` (`Sidebar`, `NavItem`), `dashboard/` (`PriceChart`, `OrderBookPanel`, `PositionsPanel`, `SignalsPanel`, `UptimePanel`), `markets/` (`DrawingCanvas`, `DrawingToolbar`, `MarketChartPanel`, `MarketWatchlist`), `infohub/` (`FlightClusterMap`), `algorithms/`, `mlops/`
- `src/infra/` — `config.rs` (compile-time `GUTLA_MODE`/`GUTLA_JAVA_BASE_URL`/`GUTLA_PYTHON_BASE_URL` via `option_env!`), `api_client.rs` (generic `ApiClient::get<T>`), `date_format.rs`
- `src/js/chart_interop.js` — the one JS interop point: wraps TradingView Lightweight Charts (vendored at `vendor/lightweight-charts.js`, loaded as a plain global script, not an npm dependency) for `PriceChart`'s `wasm-bindgen` calls. `DrawingCanvas` needs no JS at all — it draws directly via `web-sys`'s native Canvas2D bindings.
- `styles/globals.css` — Tailwind v4 `@theme` tokens, graphite + steel palette (owner-approved 2026-09-25)
- `src-tauri/` — the Rust shell, unchanged by this rewrite

## Dev

```
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
cd src-tauri && cargo tauri dev
```

`Trunk.toml` runs `pnpm dlx @tailwindcss/cli` as a pre-build hook to compile `styles/globals.css` — pnpm is dev/build tooling only here, never a runtime dependency of the shipped app (same principle as Docker, see root `CLAUDE.md`). On Windows, Trunk's hook spawns `pnpm.cmd` directly (no shell), not the bare `pnpm` name — a portability wrinkle to revisit if this is ever built on macOS/Linux.

**Verified**: `cargo check --target wasm32-unknown-unknown` is clean (no errors, no warnings). `trunk build` succeeds end-to-end — Tailwind hook runs, `cargo build` compiles, `wasm-bindgen` post-processes, `dist/` contains the wasm binary, JS glue, hashed CSS, the vendored chart library, and the `chart_interop.js` snippet. `trunk serve` was started and answered `200` with the correct HTML bootstrap on `http://localhost:1420/`. **Not verified**: the actual native window (`cargo tauri dev`) and interactive behavior (canvas drawing, chart rendering, routing clicks) — no browser or display was available in this session; both need the owner's own interactive run, same as the previous React frontend's dev server before it.
