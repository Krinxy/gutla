# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-21
# ---
import httpx

from gutla_connectors.llm.llm_provider import LLMProvider
from gutla_connectors.llm.prompt_request import PromptRequest
from gutla_connectors.llm.prompt_response import PromptResponse


class JevProvider(LLMProvider):
    def __init__(
        self,
        api_key,
        base_url="https://ai-gateway.vercel.sh/typesafe",
        model="typesafe-ai/jev",
        timeout_seconds=30.0,
        default_temperature=0.7,
        default_max_tokens=1024,
    ):
        super().__init__("jev", default_temperature, default_max_tokens)
        self.api_key = api_key
        self.base_url = base_url
        self.model = model
        self.timeout_seconds = timeout_seconds

    def generate(self, request: PromptRequest) -> PromptResponse:
        response = httpx.post(
            f"{self.base_url}/chat/completions",
            headers={"Authorization": f"Bearer {self.api_key}"},
            json={
                "model": self.model,
                "messages": [{"role": "user", "content": request.prompt}],
                "max_tokens": self._resolve_max_tokens(request),
                "temperature": self._resolve_temperature(request),
            },
            timeout=self.timeout_seconds,
        )
        response.raise_for_status()
        payload = response.json()
        text = payload["choices"][0]["message"]["content"]
        return PromptResponse(provider=self.name, text=text, raw=payload)
