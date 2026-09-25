# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-21
# ---
from abc import ABC, abstractmethod

from gutla_connectors.llm.prompt_request import PromptRequest
from gutla_connectors.llm.prompt_response import PromptResponse


class LLMProvider(ABC):
    def __init__(self, name, default_temperature=0.7, default_max_tokens=1024):
        self.name = name
        self.default_temperature = default_temperature
        self.default_max_tokens = default_max_tokens

    def _resolve_temperature(self, request: PromptRequest) -> float:
        return request.temperature if request.temperature is not None else self.default_temperature

    def _resolve_max_tokens(self, request: PromptRequest) -> int:
        return request.max_tokens if request.max_tokens is not None else self.default_max_tokens

    @abstractmethod
    def generate(self, request: PromptRequest) -> PromptResponse:
        raise NotImplementedError
