# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-25
# ---
class Registry:
    def __init__(self):
        self.entries = {}

    def register(self, name, implementation):
        self.entries[name] = implementation

    def resolve(self, name):
        if name not in self.entries:
            raise KeyError(f"no registry entry for '{name}'")
        return self.entries[name]
