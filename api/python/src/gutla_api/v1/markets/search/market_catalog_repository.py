# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
from gutla_api.v1.dto.market_instrument import MarketInstrument


class MarketCatalogRepository:
    def __init__(self, client, index_name="gutla-market-catalog"):
        self.client = client
        self.index_name = index_name
        self.mapping = {
            "properties": {
                "symbol": {"type": "search_as_you_type"},
                "name": {"type": "search_as_you_type"},
                "category": {"type": "keyword"},
                "exchange": {"type": "keyword"},
            }
        }

    def get_instruments(self, query=None, category=None, size=50):
        must = []
        if query:
            must.append(
                {
                    "multi_match": {
                        "query": query,
                        "type": "bool_prefix",
                        "fields": ["symbol^3", "symbol._2gram^3", "symbol._3gram^3", "name", "name._2gram", "name._3gram"],
                    }
                }
            )
        if category:
            must.append({"term": {"category": category}})
        body = {"query": {"bool": {"must": must}} if must else {"match_all": {}}, "size": size}
        response = self.client.search(index=self.index_name, body=body)
        return [MarketInstrument(**hit["_source"]) for hit in response["hits"]["hits"]]

    def get_categories(self):
        body = {"size": 0, "aggs": {"categories": {"terms": {"field": "category", "size": 20}}}}
        response = self.client.search(index=self.index_name, body=body)
        return [bucket["key"] for bucket in response["aggregations"]["categories"]["buckets"]]

    def add_instruments(self, instruments: list[MarketInstrument]):
        if not self.client.indices.exists(index=self.index_name):
            self.client.indices.create(index=self.index_name, mappings=self.mapping)
        for instrument in instruments:
            self.client.index(index=self.index_name, id=instrument.symbol, document=instrument.model_dump())
        self.client.indices.refresh(index=self.index_name)
