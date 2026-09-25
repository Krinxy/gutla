# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import sys

import httpx

from gutla_api.settings import Settings


class HealthCheckRunner:
    def __init__(self):
        self.settings = Settings()
        self.timeout_seconds = 3.0

    def _check_one(self, language, base_url):
        url = f"{base_url}/{language}/api/v1/health"
        try:
            response = httpx.get(url, timeout=self.timeout_seconds)
            if response.status_code == 200:
                return True, response.json()
            return False, f"HTTP {response.status_code}"
        except httpx.HTTPError as error:
            return False, str(error)

    def _print_result(self, language, healthy, detail):
        status = "UP" if healthy else "DOWN"
        print(f"[{status}] {language}: {detail}")

    def run(self):
        if not self.settings.services:
            print("no services configured under config/config.yaml:services")
            return 1
        all_healthy = True
        for language, entry in self.settings.services.items():
            healthy, detail = self._check_one(language, entry["base_url"])
            self._print_result(language, healthy, detail)
            all_healthy = all_healthy and healthy
        return 0 if all_healthy else 1

    @staticmethod
    def start():
        sys.exit(HealthCheckRunner().run())


if __name__ == "__main__":
    HealthCheckRunner.start()
