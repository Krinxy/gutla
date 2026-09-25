# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from abc import ABC, abstractmethod
from pathlib import Path


class ModelSource(ABC):
    def __init__(self, name):
        self.name = name

    @abstractmethod
    def fetch(self, cache_dir: Path) -> Path:
        raise NotImplementedError
