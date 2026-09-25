# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
import sys

import yaml

from gutla_api.settings import Settings
from gutla_api.v1.dto.market_instrument import MarketInstrument
from gutla_api.v1.markets.search.market_catalog_repository import MarketCatalogRepository
from gutla_connectors.search import ElasticsearchConnector


class SearchSeedRunner:
    def __init__(self):
        self.settings = Settings()
        self.catalog_path = self.settings.department_dir / "config" / "market_catalog.yaml"
        self.connector = ElasticsearchConnector(self.settings.elasticsearch_url)

    def _load_instruments(self):
        with self.catalog_path.open("r", encoding="utf-8") as file:
            raw = yaml.safe_load(file) or {}
        return [MarketInstrument(**entry) for entry in raw.get("instruments", [])]

    def run(self):
        instruments = self._load_instruments()
        print(f"seeding {len(instruments)} instruments into elasticsearch at {self.settings.elasticsearch_url}")
        client = self.connector.connect(wait_seconds=60, poll_interval_seconds=2)
        repository = MarketCatalogRepository(client)
        repository.add_instruments(instruments)
        self.connector.close()
        print("done")
        return 0

    @staticmethod
    def start():
        sys.exit(SearchSeedRunner().run())


if __name__ == "__main__":
    SearchSeedRunner.start()
