# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from datetime import datetime

from pydantic import BaseModel


class FlightClusterSignal(BaseModel):
    location: str
    aircraft_count: int
    notable_passenger_estimate: int
    detected_at: datetime
    source: str
