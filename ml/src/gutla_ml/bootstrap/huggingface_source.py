# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from pathlib import Path

from huggingface_hub import snapshot_download

from gutla_ml.bootstrap.model_source import ModelSource


class HuggingFaceSource(ModelSource):
    def __init__(self, repo_id, revision="main"):
        super().__init__(f"huggingface:{repo_id}")
        self.repo_id = repo_id
        self.revision = revision

    def fetch(self, cache_dir: Path) -> Path:
        local_dir = cache_dir / "huggingface" / self.repo_id.replace("/", "__")
        return Path(snapshot_download(repo_id=self.repo_id, revision=self.revision, local_dir=local_dir))
