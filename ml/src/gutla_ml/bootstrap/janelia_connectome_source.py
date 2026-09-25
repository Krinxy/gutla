# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from pathlib import Path

from gutla_ml.bootstrap.model_source import ModelSource


class JaneliaConnectomeSource(ModelSource):
    def __init__(self, server, dataset, token):
        super().__init__(f"connectome:{dataset}")
        self.server = server
        self.dataset = dataset
        self.token = token

    def fetch(self, cache_dir: Path) -> Path:
        from neuprint import Client, fetch_synapse_connections

        client = Client(self.server, dataset=self.dataset, token=self.token)
        connections = fetch_synapse_connections(client=client)
        local_path = cache_dir / "connectome" / f"{self.dataset}.parquet"
        local_path.parent.mkdir(parents=True, exist_ok=True)
        connections.to_parquet(local_path)
        return local_path
