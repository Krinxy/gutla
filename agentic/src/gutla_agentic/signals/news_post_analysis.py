# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from datetime import datetime

from pydantic import BaseModel


class NewsPostAnalysis(BaseModel):
    source: str
    post_id: str
    published_at: datetime
    summary: str
    market_relevance_score: float
    related_assets: list[str]
