# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import os
from pathlib import Path

import yaml


class Settings:
    def __init__(self):
        self.repo_root = self._resolve_repo_root()
        self.department_dir = self.repo_root / "api" / "python"
        self.department_config_path = self.department_dir / "config" / "config.yaml"
        self.root_config_path = self.repo_root / "config" / "config.yaml"

        department_config = self._load(self.department_config_path)
        root_config = self._load(self.root_config_path)

        self.environment = root_config.get("environment", "dev")
        self.mode = root_config.get("mode", "mock")
        self.services = root_config.get("services", {})

        self.service_name = department_config.get("service_name", "gutla-api-python")
        self.api_prefix = department_config.get("api_prefix", "/python/api")
        self.api_version = department_config.get("api_version", "v1")
        self.host = department_config.get("host", "0.0.0.0")
        self.port = department_config.get("port", 8001)
        self.cors_origins = department_config.get("cors_origins", ["http://localhost:1420", "tauri://localhost"])
        self.elasticsearch_url = os.environ.get("GUTLA_ELASTICSEARCH_URL", "http://localhost:9200")

    def _resolve_repo_root(self):
        app_root = os.environ.get("GUTLA_APP_ROOT")
        if app_root:
            return Path(app_root)
        return Path(__file__).resolve().parent.parent.parent.parent.parent

    def _load(self, path):
        if not path.exists():
            return {}
        with path.open("r", encoding="utf-8") as file:
            return yaml.safe_load(file) or {}
