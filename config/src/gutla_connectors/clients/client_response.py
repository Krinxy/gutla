# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-26
# ---
from pydantic import BaseModel


class ClientResponse(BaseModel):
    status_code: int
    body: dict | None = None
    raw: str | None = None
