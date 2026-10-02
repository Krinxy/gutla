# ui

The native trading app: a Tauri shell (Rust) around a Leptos (Rust → WASM) frontend, compiled to a single `.exe` and packaged as a `.msi` via WiX. Fixed window (1440×900, `resizable: false`) — not user-resizable by design, so layout bugs surface at the sizes actually tested rather than hiding at an arbitrary one.

Rewritten from React on 2026-09-25 as part of the owner-mandated architecture pivot — see root `CLAUDE.md`'s "Native app (`ui/`)" section for the full context.

## Structure

- `src/pages/` — one route per file (`home_page.rs`, `dashboard_page.rs`, `markets_page.rs`, `portfolio_page.rs`, `newsfeed_page.rs`, `info_hub_page.rs`, `algorithms_page.rs`, `mlops_page.rs`, `settings_page.rs`, `orders_page.rs`, `algo_performance_page.rs`, `algo_mapping_page.rs`, `uncertain_signals_page.rs`)
- `src/handlers/` — one handler per data domain, each owning its `ApiClient` (java/python base URL), mock-vs-live branching, and mock data — the isolation layer between a page and the network, mirrored from the backend's Handler/Router split
- `src/components/` — `layout/` (`IntroSplash`, `NavDock`, `NavDockItem`), `home/` (`ValueHistoryChart`, `AllocationDonut`, `HomeTile`, `NewsPanel` — self-built SVG, no chart library), `dashboard/` (`PriceChart`, `OrderBookPanel`, `PositionsPanel`, `SignalsPanel`, `UptimePanel`), `markets/` (`DrawingCanvas`, `DrawingToolbar`, `MarketChartPanel`, `MarketWatchlist`), `infohub/` (`FlightClusterMap`, `AircraftLayer`, `KindMultiSelect`, `AircraftDetailCard`), `algorithms/`, `mlops/`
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

`Trunk.toml` runs `pnpm dlx @tailwindcss/cli` as a pre-build hook to compile `styles/globals.css` — pnpm is dev/build tooling only here, never a runtime dependency of the shipped app (same principle as Docker, see root `CLAUDE.md`). The hook runs `node tools/tailwind_build.js`, which spawns `pnpm` through a shell, so the same config works on Windows and Linux (Trunk itself spawns hooks without a shell and cannot resolve `pnpm.cmd` or `pnpm` portably).

**Verified**: `cargo check --target wasm32-unknown-unknown` is clean (no errors, no warnings). `trunk build` succeeds end-to-end — Tailwind hook runs, `cargo build` compiles, `wasm-bindgen` post-processes, `dist/` contains the wasm binary, JS glue, hashed CSS, the vendored chart library, and the `chart_interop.js` snippet. `trunk serve` was started and answered `200` with the correct HTML bootstrap on `http://localhost:1420/`. **Not verified**: the actual native window (`cargo tauri dev`) and interactive behavior (canvas drawing, chart rendering, routing clicks) — no browser or display was available in this session; both need the owner's own interactive run, same as the previous React frontend's dev server before it.


## Arch Linux

```
sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 librsvg libappindicator-gtk3 openssl xdotool \
  gst-plugins-good gst-plugins-bad gst-libav jdk21-openjdk pnpm uv rustup trunk
sudo archlinux-java set java-21-openjdk
rustup default stable && rustup target add wasm32-unknown-unknown
cargo install tauri-cli --version "^2" --locked
```

`gst-*` is what lets WebKitGTK play the intro video. Docker is only needed for Elasticsearch (Markets search, `pnpm gutla:up`), never by the app itself. If the window renders blank under Wayland/NVIDIA, start with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

## Intro and navigation

On launch `IntroSplash` plays `public/media/intro.mp4` (drop your own file there; click or any key skips). Without the file it falls back to an animated logo for about 2.4s. `NavDock` is the floating glass navbar: `Ctrl+Alt+Space` toggles it, `Esc` hides it, hovering the bottom screen edge shows it again.
