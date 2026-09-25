# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import os

from gutla_connectors.llm.anthropic_provider import AnthropicProvider
from gutla_connectors.llm.jev_provider import JevProvider
from gutla_connectors.llm.llm_router import LLMRouter
from gutla_connectors.llm.openai_provider import OpenAiProvider


class LLMRouterFactory:
    def __init__(self, config):
        self.config = config
        self.provider_classes = {
            "jev": JevProvider,
            "anthropic": AnthropicProvider,
            "openai": OpenAiProvider,
        }

    def _build_provider(self, name, entry):
        provider_class = self.provider_classes[name]
        api_key = os.environ.get(entry["api_key_env"], "")
        return provider_class(api_key=api_key, **entry.get("kwargs", {}))

    def build(self) -> LLMRouter:
        providers = {}
        for name, entry in self.config.get("providers", {}).items():
            if entry.get("enabled", False):
                providers[name] = self._build_provider(name, entry)
        return LLMRouter(providers, self.config.get("hierarchy", []))
