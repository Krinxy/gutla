# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from gutla_api.v1.health import HealthRouter
from gutla_api.v1.markets.search import MarketSearchRouter


class Application:
    def __init__(self, settings):
        self.settings = settings
        self.health = HealthRouter(settings)
        self.market_search = MarketSearchRouter(settings)
        self.asgi = self._build_asgi()

    def _build_asgi(self):
        asgi = FastAPI(title=self.settings.service_name, version=self.settings.api_version)
        asgi.add_middleware(
            CORSMiddleware,
            allow_origins=self.settings.cors_origins,
            allow_methods=["GET"],
            allow_headers=["*"],
        )
        asgi.include_router(self.health.router, prefix=self.settings.api_prefix)
        asgi.include_router(self.market_search.router, prefix=self.settings.api_prefix)
        return asgi
