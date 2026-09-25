# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
from abc import ABC, abstractmethod


class VectorStoreConnector(ABC):
    def __init__(self, name):
        self.name = name

    @abstractmethod
    def upsert(self, document_id, embedding, metadata):
        raise NotImplementedError

    @abstractmethod
    def query(self, embedding, top_k):
        raise NotImplementedError
