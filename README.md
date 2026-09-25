# gutla

Crypto trading bot, built as a set of separated microservices (Python, Rust, C++, Go, Java, TS) behind one gateway, sharing one repo. Architecture and code-of-conduct: [CLAUDE.md](./CLAUDE.md).

## Setup

```
git config core.hooksDir .githooks   # enables the file-header pre-commit hook
uv sync                              # installs the Python workspace (api/python, ml, agentic)
```

Requires [uv](https://docs.astral.sh/uv/) and Python 3.13+.
