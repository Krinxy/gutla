# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from pydantic import BaseModel


class HealthResponse(BaseModel):
    service: str
    status: str
    version: str
    environment: str
    mode: str
