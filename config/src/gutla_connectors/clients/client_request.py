# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-26
# ---
from pydantic import BaseModel


class ClientRequest(BaseModel):
    path: str
    params: dict[str, str] | None = None
