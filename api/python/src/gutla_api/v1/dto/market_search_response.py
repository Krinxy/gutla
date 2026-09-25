# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
from pydantic import BaseModel

from gutla_api.v1.dto.market_instrument import MarketInstrument


class MarketSearchResponse(BaseModel):
    results: list[MarketInstrument]
    categories: list[str]
