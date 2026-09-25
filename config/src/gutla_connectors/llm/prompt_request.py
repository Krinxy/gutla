# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from pydantic import BaseModel


class PromptRequest(BaseModel):
    prompt: str
    max_tokens: int | None = None
    temperature: float | None = None
