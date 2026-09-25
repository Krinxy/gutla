# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
from fastapi import APIRouter, HTTPException

from gutla_api.v1.dto.market_search_response import MarketSearchResponse
from gutla_api.v1.markets.search.market_catalog_repository import MarketCatalogRepository
from gutla_connectors.search import ElasticsearchConnector


class MarketSearchRouter:
    def __init__(self, settings):
        self.settings = settings
        self.connector = ElasticsearchConnector(settings.elasticsearch_url)
        self.repository = None
        self.router = APIRouter()
        self.router.add_api_route(
            "/v1/markets/search",
            self.get_search,
            methods=["GET"],
            response_model=MarketSearchResponse,
        )

    def _resolve_repository(self):
        if self.repository is None:
            client = self.connector.connect(wait_seconds=3, poll_interval_seconds=1)
            self.repository = MarketCatalogRepository(client)
        return self.repository

    def get_search(self, q: str | None = None, category: str | None = None) -> MarketSearchResponse:
        try:
            repository = self._resolve_repository()
        except ConnectionError as error:
            raise HTTPException(status_code=503, detail=str(error)) from error
        return MarketSearchResponse(
            results=repository.get_instruments(query=q, category=category),
            categories=repository.get_categories(),
        )
