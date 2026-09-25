# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
from pydantic import BaseModel


class MarketInstrument(BaseModel):
    symbol: str
    name: str
    category: str
    exchange: str
