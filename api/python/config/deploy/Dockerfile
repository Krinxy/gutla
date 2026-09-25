FROM python:3.13-slim
COPY --from=ghcr.io/astral-sh/uv:0.12.17 /uv /uvx /usr/local/bin/

WORKDIR /app
ENV GUTLA_APP_ROOT=/app
COPY pyproject.toml uv.lock* ./
COPY api/python ./api/python
COPY ml ./ml
COPY agentic ./agentic
COPY config ./config

RUN uv sync --project api/python --no-dev --no-editable

EXPOSE 8091
CMD ["uv", "run", "--project", "api/python", "--frozen", "--no-sync", "gutla-api-python"]
