# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import uvicorn

from gutla_api.app import Application
from gutla_api.settings import Settings


class Main:
    def __init__(self):
        self.settings = Settings()
        self.app = Application(self.settings)

    def run(self):
        uvicorn.run(self.app.asgi, host=self.settings.host, port=self.settings.port)

    @staticmethod
    def start():
        Main().run()


if __name__ == "__main__":
    Main.start()
