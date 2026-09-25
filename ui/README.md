# ui

The native trading app: a Tauri shell (Rust) around a React + shadcn/ui frontend, compiled to a single `.exe` and packaged as a `.msi` via WiX. Fixed window (1440×900, `resizable: false`) — not user-resizable by design, so layout bugs surface at the sizes actually tested rather than hiding at an arbitrary one.

## Structure

- `src/pages/` — one route per file (`DashboardPage.tsx` built; `Markets`/`Algorithms`/`MLOps`/`Settings` are `PlaceholderPage` stubs, not built yet)
- `src/components/layout/` — `Sidebar`, `NavItem`
- `src/components/dashboard/` — `PriceChart` (candlesticks + volume via `lightweight-charts`), `OrderBookPanel`, `PositionsPanel`, `SignalsPanel`, `UptimePanel` — currently mock data, not wired to `api/python` yet
- `src/lib/utils.ts` — `cn()` (shadcn/ui convention)
- `src/styles/globals.css` — Tailwind v4 `@theme` tokens matching the approved dashboard palette
- `src-tauri/` — the Rust shell

## Dev

```
pnpm install
pnpm tauri dev
```

Runs natively (Rust + a real window) — not Docker-wrapped like `api/python`, see root `CLAUDE.md`.

**Verified**: `pnpm build` (tsc + vite build) succeeds clean, the Vite dev server serves and transforms every source file without error, and `cargo check` in `src-tauri/` compiles clean. `cargo tauri dev`/`pnpm tauri dev` itself (the actual native window) hasn't been run — that needs an interactive session, not a background tool call.
