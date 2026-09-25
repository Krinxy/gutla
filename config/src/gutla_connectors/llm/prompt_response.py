# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from pydantic import BaseModel


class PromptResponse(BaseModel):
    provider: str
    text: str
    raw: dict | None = None
