# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-26
# ---
import os

from gutla_connectors.clients.external_api_client import ExternalApiClient
from gutla_connectors.registry import Registry


class ExternalApiClientFactory:
    def __init__(self, config):
        self.config = config

    def _build_client(self, name, entry):
        api_key = os.environ.get(entry["api_key_env"], "") if entry.get("api_key_env") else None
        return ExternalApiClient(
            name=name,
            base_url=entry["base_url"],
            params=entry.get("params", {}),
            api_key=api_key,
        )

    def build(self) -> Registry:
        registry = Registry()
        for name, entry in self.config.get("clients", {}).items():
            if entry.get("enabled", False):
                registry.register(name, self._build_client(name, entry))
        return registry
