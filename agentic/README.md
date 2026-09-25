# agentic

Agent/LLM orchestration and agentic routing — kept separate from `api/` because it's a different concern: deciding *which* tool/service to call and how to sequence that, not serving one fixed endpoint. Python (`gutla-agentic` in the uv workspace).

Every LLM call made from here is typed at the boundary (Pydantic `BaseModel` request/response), never a bare dict — see the root `CLAUDE.md` "LLM connectors" section. No agents implemented yet.
