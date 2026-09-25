# config/

The one repo-wide config surface — cross-cutting values more than one department needs (environment/mode flags, connector definitions, shared base models). Department-specific tunables live in `<department>/config/` instead, created once that department has real services to configure.

- `config.yaml` — committed, non-secret tunables: `environment` (dev/prod), `mode` (mock/live), `services` (per-language base URLs), `llm` (provider hierarchy/config), `clients` (external-API-client config, see below), and the `connectors` map — base URLs and key *names* only, never key values.
- `src/gutla_connectors/` — the actual installable package (`gutla-connectors`), a uv workspace member. `llm/` (`LLMProvider`, `JevProvider`/`AnthropicProvider`/`OpenAiProvider`, `LLMRouter`, `LLMRouterFactory`), `database/` (`PostgresConnector`, `VectorStoreConnector`), `search/` (`ElasticsearchConnector`), `clients/` (`ExternalApiClient`/`ExternalApiClientFactory`, config-driven external API clients — root `CLAUDE.md`'s "External API clients" section), `registry/` (the generic `Registry` class used across the repo — root `CLAUDE.md`'s "Registry / adapter pattern" section).
- `connectors/` (root-level, doc-only) — a stale placeholder from before the package moved to `src/gutla_connectors/`; kept only because a README lives there, no code belongs in it.
- Secret *values* live in `.env` locally (gitignored) or a secret manager in prod, resolved through a connector class — never hardcoded here.
