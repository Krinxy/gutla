# config/

The one repo-wide config surface — cross-cutting values more than one department needs (environment/mode flags, connector definitions, shared base models). Department-specific tunables live in `<department>/config/` instead, created once that department has real services to configure.

- `config.yaml` — committed, non-secret tunables: `environment` (dev/prod), `mode` (mock/live), and the `connectors` map (base URLs, key *names* — never key values).
- `connectors/` — one class per external connector (AWS, secret manager, LLM providers), base models/abstract classes subclassed per concrete provider. Empty until the first connector (TypeSafe AI's `jev` via Vercel AI Gateway) is actually wired up — see the root `CLAUDE.md` "LLM connectors" section for the open question that has to be resolved first (Gateway key vs. BYOK key).
- Secret *values* live in `.env` locally (gitignored) or a secret manager in prod, resolved through a connector class — never hardcoded here.
