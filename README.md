# gutla

Native crypto trading desktop app with a microservice backend. Tauri shell (Rust) around a Leptos (Rust/WASM) frontend, a Java API gateway, a Python service for ML routes, and `ml/` and `agentic/` for the learning and orchestration side.

Architecture and house rules: [CLAUDE.md](./CLAUDE.md). Cross-department overview: [docs/context-map.md](./docs/context-map.md).

## Layout

| Directory | What it is |
| --- | --- |
| `ui/` | Tauri desktop app (frameless floating overlay), Leptos frontend |
| `api/java` | API gateway and all regular backend routes (JDK only, no build tool) |
| `api/python` | FastAPI service for ML-serving routes |
| `ml/` | ML pipeline, config-driven algorithm registry |
| `agentic/` | LLM/agent orchestration |
| `config/` | Repo-wide config and shared connectors (LLM, database, search) |

## Quick start

Needs Node with pnpm. Everything else is installed or checked by the bootstrap.

```
git config core.hooksPath .githooks   # file-header pre-commit hook
cp .env.example .env                  # then fill in your own keys, never commit .env
pnpm gutla:install                    # JDK 21, uv, Python workspace, Rust/Tauri toolchain
pnpm gutla:up                         # Elasticsearch, Java gateway, Python API, app window
pnpm gutla:health                     # check both services
```

`pnpm gutla:down` stops Elasticsearch (the only Docker dependency in dev).

## Status

Early stage. Market data and most pages run on mock data; market search and the OpenSky flight recorder are live. No tests yet, CI covers lint, compile and secret scanning. This is not financial advice and not a licensed trading product.
