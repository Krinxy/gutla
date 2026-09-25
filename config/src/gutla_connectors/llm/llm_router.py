# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from gutla_connectors.llm.prompt_request import PromptRequest
from gutla_connectors.llm.prompt_response import PromptResponse


class LLMRouter:
    def __init__(self, providers, hierarchy):
        self.providers = providers
        self.hierarchy = hierarchy

    def _candidate_order(self, override):
        if override is not None:
            return [override]
        return self.hierarchy

    def generate(self, request: PromptRequest, override: str | None = None) -> PromptResponse:
        last_error = None
        for name in self._candidate_order(override):
            provider = self.providers.get(name)
            if provider is None:
                continue
            try:
                return provider.generate(request)
            except Exception as error:
                last_error = error
                continue
        raise RuntimeError(f"no configured LLM provider could serve the request: {last_error}")
