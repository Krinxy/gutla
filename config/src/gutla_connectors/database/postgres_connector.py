# ---
# Owner: Krinxy <dominic.bechtold@icloud.com>
# Contributors: Krinxy <dominic.bechtold@icloud.com>
# Last modified: 2026-09-20
# ---
import psycopg


class PostgresConnector:
    def __init__(self, dsn):
        self.dsn = dsn
        self.connection = None

    def connect(self):
        self.connection = psycopg.connect(self.dsn)
        return self.connection

    def close(self):
        if self.connection is not None:
            self.connection.close()
            self.connection = None
