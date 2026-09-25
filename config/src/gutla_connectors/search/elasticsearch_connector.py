# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-23
# ---
import time


class ElasticsearchConnector:
    def __init__(self, url):
        self.url = url
        self.client = None

    def connect(self, wait_seconds=60, poll_interval_seconds=2):
        from elasticsearch import Elasticsearch

        self.client = Elasticsearch(self.url)
        deadline = time.monotonic() + wait_seconds
        while time.monotonic() < deadline:
            if self.client.ping():
                return self.client
            time.sleep(poll_interval_seconds)
        raise ConnectionError(f"elasticsearch at {self.url} did not become reachable within {wait_seconds}s")

    def close(self):
        if self.client is not None:
            self.client.close()
            self.client = None
