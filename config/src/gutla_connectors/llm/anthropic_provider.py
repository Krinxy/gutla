# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-21
# ---
from anthropic import Anthropic

from gutla_connectors.llm.llm_provider import LLMProvider
from gutla_connectors.llm.prompt_request import PromptRequest
from gutla_connectors.llm.prompt_response import PromptResponse


class AnthropicProvider(LLMProvider):
    def __init__(self, api_key, model="claude-sonnet-5", default_temperature=0.7, default_max_tokens=1024):
        super().__init__("anthropic", default_temperature, default_max_tokens)
        self.client = Anthropic(api_key=api_key)
        self.model = model

    def generate(self, request: PromptRequest) -> PromptResponse:
        message = self.client.messages.create(
            model=self.model,
            max_tokens=self._resolve_max_tokens(request),
            temperature=self._resolve_temperature(request),
            messages=[{"role": "user", "content": request.prompt}],
        )
        text = "".join(block.text for block in message.content if block.type == "text")
        return PromptResponse(provider=self.name, text=text, raw=message.model_dump())
