# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-26
# ---
import httpx

from gutla_connectors.clients.client_request import ClientRequest
from gutla_connectors.clients.client_response import ClientResponse


class ExternalApiClient:
    def __init__(self, name, base_url, params=None, api_key=None, timeout_seconds=10.0):
        self.name = name
        self.base_url = base_url
        self.default_params = params or {}
        self.api_key = api_key
        self.timeout_seconds = timeout_seconds

    def _headers(self):
        if self.api_key:
            return {"Authorization": f"Bearer {self.api_key}"}
        return {}

    def get(self, request: ClientRequest) -> ClientResponse:
        merged_params = {**self.default_params, **(request.params or {})}
        response = httpx.get(
            f"{self.base_url}{request.path}",
            params=merged_params,
            headers=self._headers(),
            timeout=self.timeout_seconds,
        )
        try:
            body = response.json()
        except ValueError:
            body = None
        return ClientResponse(status_code=response.status_code, body=body, raw=None if body is not None else response.text)
