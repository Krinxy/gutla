# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import sys
from pathlib import Path

import yaml

from gutla_ml.bootstrap.huggingface_source import HuggingFaceSource
from gutla_ml.bootstrap.janelia_connectome_source import JaneliaConnectomeSource


class BootstrapRunner:
    def __init__(self):
        self.department_dir = Path(__file__).resolve().parent.parent.parent.parent
        self.config_path = self.department_dir / "config" / "config.yaml"
        self.cache_dir = self.department_dir / ".cache"
        self.source_classes = {
            "huggingface": HuggingFaceSource,
            "connectome": JaneliaConnectomeSource,
        }
        self.entries = self._load_entries()

    def _load_entries(self):
        if not self.config_path.exists():
            return {}
        with self.config_path.open("r", encoding="utf-8") as file:
            config = yaml.safe_load(file) or {}
        return config.get("bootstrap", {})

    def _fetch_one(self, name, entry):
        source_class = self.source_classes[name]
        source = source_class(**entry.get("kwargs", {}))
        local_path = source.fetch(self.cache_dir)
        print(f"[fetched] {source.name} -> {local_path}")

    def run(self):
        enabled = {name: entry for name, entry in self.entries.items() if entry.get("enabled", False)}
        if not enabled:
            print("no bootstrap sources enabled under ml/config/config.yaml:bootstrap")
            return 0
        for name, entry in enabled.items():
            self._fetch_one(name, entry)
        return 0

    @staticmethod
    def start():
        sys.exit(BootstrapRunner().run())


if __name__ == "__main__":
    BootstrapRunner.start()
