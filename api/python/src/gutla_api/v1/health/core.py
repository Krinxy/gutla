# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from fastapi import APIRouter

from gutla_api.v1.dto.health_response import HealthResponse


class HealthRouter:
    def __init__(self, settings):
        self.settings = settings
        self.router = APIRouter()
        self.router.add_api_route(
            "/v1/health",
            self.get_health,
            methods=["GET"],
            response_model=HealthResponse,
        )

    def get_health(self) -> HealthResponse:
        return HealthResponse(
            service=self.settings.service_name,
            status="ok",
            version=self.settings.api_version,
            environment=self.settings.environment,
            mode=self.settings.mode,
        )
