# gutla — bounded context map

Owner-requested (2026-09-25, Phase C of the architecture pivot): a DDD-style map of the repo's bounded contexts and their shared kernel, so cross-functional dependencies are visible instead of implicit. This is documentation only — it doesn't introduce new runtime code, it names what already exists (and, where noted, what's still just a mock/DTO with no real backend behind it yet).

## Bounded contexts

### Markets

Owns instrument search, tickers, order books, and candle data.

- **Data**: `MarketInstrument`, `MarketTicker`, `MarketSearchResult`, `CandleSeries` (`ui/src/handlers/markets_handler.rs`, `candles_handler.rs`, `order_book_handler.rs`); `MarketInstrument`/`MarketSearchResponse` server-side (`api/java/src/gutla/v1/markets/search/`, `api/java/src/gutla/v1/markets/search/`).
- **Real backend**: `GET /java/api/v1/markets/search` (Elasticsearch-backed, see root `CLAUDE.md`'s "Market search" section) — the one route in this context that's actually live end-to-end.
- **Mock only, no backend yet**: ticker, order book, candles, top performers.
- **User stories**:
  - "As a trader, I search the instrument catalog by symbol/name/category" — depends on the Shared Kernel's `ApiClient` + `MapperRegistry` (below), and on `api/java`'s Elasticsearch connector.
  - "As a trader, I watch a symbol's live order book and candles" — currently self-contained (mock data), will depend on a real market-data ingestion source once one is chosen (none picked yet, same open-question status as "Signal sources" below).

### Portfolio

Owns holdings, positions, and the dashboard summary figures.

- **Data**: `DashboardSummary`, `Holding`, `Position`, orders (`ui/src/handlers/portfolio_handler.rs`, `positions_handler.rs`, `orders_handler.rs`).
- **Real backend**: none yet — entirely mock.
- **User stories**:
  - "As the owner, I see my portfolio value and today's holdings" — depends on the Shared Kernel's `ApiClient` only; no cross-context dependency today, but will eventually need real trade/position data from wherever the bot's execution layer ends up living (not built yet).

### Signals / Agentic

Owns the "outside-world observation" side: news relevance scoring and the private-jet-cluster signal concept.

- **Data**: `Signal` (`ui/src/handlers/signals_handler.rs`, algorithm-generated, no real algorithm yet); `NewsPostAnalysis` (`ui/src/handlers/news_handler.rs`, mirrors `agentic/src/gutla_agentic/signals/news_post_analysis.py`); `FlightClusterSignal` (`ui/src/handlers/flights_handler.rs`, mirrors `agentic/src/gutla_agentic/signals/flight_cluster_signal.py`).
- **Real backend**: `api/java`'s `flight` service (`gutla/v1/flight/`, root `CLAUDE.md`'s "Flight service" section) records anonymous OpenSky aircraft states hourly to per-device CSV and serves `/java/api/v1/flight/tracks` and `/flight/tick`; the cluster/news DTOs in `agentic/` still have no ingestion.
- **User stories**:
  - "As the owner, I want an algorithm to flag market-relevant news" — depends on the Shared Kernel's LLM connector (`gutla_connectors.llm`, specifically the `jev` provider per its default hierarchy position) once this actually gets wired up; today it's mock data with no LLM call at all.
  - "As the owner, I want private-jet clustering treated as a market signal" — explicitly research-only per CLAUDE.md, not a live feed; the frontend's `Info Hub` page visualizes the *shape* of this idea on mock coordinates, nothing more.

### ML

Owns algorithm training/selection and the dataset/model bootstrap pipeline.

- **Data**: `AlgorithmSummary`, `AlgorithmDetail`, `AlgorithmStatus` (`ui/src/handlers/algorithms_handler.rs`) — these describe algorithms that **do not exist yet**; `ml/`'s own state today is only `BootstrapRunner`/`HuggingFaceSource`/`JaneliaConnectomeSource` (`ml/src/gutla_ml/bootstrap/`), no training/pipeline code, no `ml/config/algorithms/*.json` manifests.
- **Real backend**: `api/python` is the department that will eventually serve ML inference routes (`v1/ml/...`, per the Phase A pivot — see root `CLAUDE.md`'s "API gateway" section), nothing built there yet beyond health.
- **User stories**:
  - "As the owner, I browse every registered algorithm and its live score history" — depends on the Shared Kernel's `Registry` (once `ml/` actually registers an algorithm through it — see root `CLAUDE.md`'s "Registry / adapter pattern") and on `ml/config/algorithms/<name>.json` manifests (planned shape documented, zero manifests exist).

### Runtime / Settings

Owns service health, deployment mode, and user-facing runtime configuration.

- **Data**: `UserSettings` (`ui/src/handlers/settings_handler.rs`); `ServiceHealthRow`, `MlopsSummary` (`ui/src/handlers/mlops_handler.rs`); `UptimeStatus` (`ui/src/handlers/uptime_handler.rs`); window size (`window_size_handler.rs`) and the per-device preferences stored locally — transparent mode, chart colors, algo mapping (`ui/src/infra/*_preference.rs`) — plus the Tauri side that positions and reports the frameless overlay window (`ui/src-tauri/src/window_*.rs`, `ipc_commands.rs`, bridged by `ui/src/infra/tauri_bridge.rs`).
- **Real backend**: `GET /<language>/api/v1/health` on both `api/java` and `api/python`, genuinely live (`UptimeHandler` pings whichever service name it's given).
- **User stories**:
  - "As the owner, I see which backend services are up and their deployment shape" — depends on the Shared Kernel's `HealthResponse` shape (below) and on `gutla-healthcheck` (`api/python`'s console script) for the equivalent server-side check.

## Shared kernel

Resources more than one bounded context depends on. Nothing here may be duplicated per-context — a context that needs one of these consumes it, it doesn't reimplement it.

- **`HealthResponse` shape** (`service`, `status`, `version`, `environment`, `mode`) — implemented independently in `api/java` and `api/python` (same DTO shape, different language, no shared code possible across the JVM/CPython boundary), consumed by the Runtime/Settings context's `UptimeHandler` and by `gutla-healthcheck`.
- **Config layering** (`config/config.yaml` → department `config/config.yaml` → env vars, see root `CLAUDE.md`'s "Config layering & precedence") — every department and every frontend handler resolves its base URLs/mode through this, never a hardcoded value.
- **`Registry` pattern** — a shared *concept*, not shared *code* (can't share an implementation across Python/Java/Rust): `config/src/gutla_connectors/registry/registry.py`, `api/java/src/gutla/registry/Registry.java`, and the frontend's `ui/src/infra/mapper_registry.rs` (`MapperRegistry`, format → domain-DTO with a fallback — the Handler-isolation pattern's mapping layer, currently demonstrated on `MarketsHandler::search_market_instruments`, the one live-wired call). Each is the idiomatic version of the same register/resolve shape for its language, per root `CLAUDE.md`'s "Language freedom" rule.
- **`gutla_connectors`** (`config/src/gutla_connectors/`) — LLM providers (`llm/`), the new `ExternalApiClientFactory`/`ExternalApiClient` (`clients/`, Phase C), `PostgresConnector`/`ElasticsearchConnector`/`VectorStoreConnector` (`database/`, `search/`). Consumed today by `agentic/` (nothing live yet) and by whichever `api/python` route eventually needs Postgres/an LLM; `api/java` cannot import this package (different language), so any Java-side external client needs its own Java implementation — see `api/java`'s own `ElasticsearchConnector`, which duplicates the *shape* of `gutla_connectors`' Elasticsearch connector for exactly that reason.
- **`ApiClient`** (`ui/src/infra/api_client.rs`) — the one HTTP-fetch wrapper every frontend handler uses; no handler calls `gloo_net` directly.

## Dev tooling

Not a bounded context, but part of how every context gets started: `pnpm gutla:install` and the `gutla:up` preflight (`tools/gutla_install_runner.mjs`, `tools/gutla_preflight_runner.mjs`) ensure JDK 21, uv, the Python workspace, the Rust/Tauri toolchain and Docker are present, and the `tools/*_resolver.mjs`/`*_runner.mjs` scripts locate each executable by absolute path instead of trusting a possibly stale shell `PATH`. Details live in root `CLAUDE.md`'s "Local commands" section.

## What this map does not do

It doesn't invent new contexts or dependencies — every entry above points at a file that exists today. Where a context's "real backend" is "none yet," that's stated plainly rather than implied away; this document tracks what's actually wired, the same standard root `CLAUDE.md` holds itself to.
