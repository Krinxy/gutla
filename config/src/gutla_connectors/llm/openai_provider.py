# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-21
# ---
from openai import OpenAI

from gutla_connectors.llm.llm_provider import LLMProvider
from gutla_connectors.llm.prompt_request import PromptRequest
from gutla_connectors.llm.prompt_response import PromptResponse


class OpenAiProvider(LLMProvider):
    def __init__(self, api_key, model, default_temperature=0.7, default_max_tokens=1024):
        super().__init__("openai", default_temperature, default_max_tokens)
        self.client = OpenAI(api_key=api_key)
        self.model = model

    def generate(self, request: PromptRequest) -> PromptResponse:
        response = self.client.chat.completions.create(
            model=self.model,
            max_tokens=self._resolve_max_tokens(request),
            temperature=self._resolve_temperature(request),
            messages=[{"role": "user", "content": request.prompt}],
        )
        text = response.choices[0].message.content
        return PromptResponse(provider=self.name, text=text, raw=response.model_dump())
